shader_type spatial;
render_mode unshaded, cull_disabled, depth_test_disabled, depth_draw_never, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
// Last pass at the low resolution: data -> palette colours. Every tone is a flat step: moonlight through the window mask, pools of light with the figures'
// shadows cut out of them, one-pixel lines, reflections in wet stone, shafts, fog in strips.
// Lights come in 16 px tiles (view/lights.rs), at most 8 per tile and 8 shadow bodies per light, so the cost of a pixel does not grow with the area.
uniform sampler2D scr : hint_screen_texture, filter_nearest, repeat_disable;
uniform sampler2D dep : hint_depth_texture, filter_nearest, repeat_disable;
uniform sampler2D nrm : hint_normal_roughness_texture, filter_nearest, repeat_disable;
uniform sampler2D ramps : filter_nearest, repeat_disable;
uniform sampler2DArray squares : filter_nearest, repeat_disable; uniform sampler2D live_air : filter_linear, repeat_enable;   // the ground as it is painted in the game (view/ground.rs): A = lit by moon or sun; the air: RGB = light above 0, 1.2, 2.4 m, A = fog
uniform sampler2D tiles : filter_nearest, repeat_disable;  // two texels per tile: 8 light numbers, 255 = none
uniform sampler2D lights : filter_nearest, repeat_disable; // column = light; row 0 xyz radius, row 1 strength kind bodies -, rows 2.. bodies xz radius height
uniform vec4 rect;
uniform vec4 bank = vec4(0.0);   // by day: a bank of sea fog behind a way that is shut: middle, half its width, the line it ends at, how far it goes back
uniform vec3 moon_dir = vec3(-0.42, 0.78, -0.46);
uniform vec3 moon_tint = vec3(0.66, 0.92, 1.08);
uniform vec3 fog_color = vec3(0.150, 0.205, 0.290);
uniform vec3 shaft_color = vec3(0.028, 0.050, 0.068);
uniform float moon = 1.0;
uniform float day = 0.0;        // 1 = sunlight: long cool shade, warm light, no shafts; lamps count for little
uniform float gloom = 0.0;      // 1 = deep under the ground: what no light reaches sinks away
uniform float dim = 0.0;        // 1 while a great spell burns: everything it does not touch sinks away
uniform float tick = 0.0;       // counts 12ths of a second
uniform float roofed = 0.0;      // with day: under a roof the shade is brown and warm, dust hangs in it
uniform float dawn = 0.0;       // with day: light from a pale sky, open water shows that sky
uniform float ink_ramp = -5.0; uniform float sky_ramp = 0.0; uniform vec2 skin_ramps = vec2(-5.0); uniform bool masked = false; uniform sampler2D mirror : filter_nearest, repeat_disable;   // one texel per 16 px tile: something may be mirrored here
uniform vec2 org;               // world pixel in the corner of the picture: patterns stick to the world, not to the glass
uniform bool reflections = true;
uniform bool shafts = true;
uniform bool hero_line = false; // accessibility: a pale line round wardens
uniform vec3 hero_shape = vec3(1.0, 0.36, 0.27); // line and dots of the local warden behind others
uniform float own_line = 0.0;   // how pale the line round the local warden is at night, 0..1
uniform bool review = false;    // review: red = the local warden, covered or not; green = lines of a warning; blue = class / 32
uniform bool unlined = false;   // review: without the lines that keep the local warden visible, to see that the check notices
uniform bool count = false;     // review: brightness = texture reads / 256
float vnoise(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(hash1(i), hash1(i + vec2(1, 0)), f.x), mix(hash1(i + vec2(0, 1)), hash1(i + vec2(1, 1)), f.x), f.y); }
void vertex() { POSITION = vec4(VERTEX.xy * 2.0, 1.0, 1.0); }
float viewz(ivec2 p, vec2 vs, mat4 ip, inout int rc) { rc++; float d = texelFetch(dep, p, 0).r; vec4 v = ip * vec4((vec2(p) + 0.5) / vs * 2.0 - 1.0, d, 1.0); return -v.z / v.w; }
float bayer(ivec2 p) { int x = p.x & 3, y = p.y & 3; int b = ((x ^ y) & 1) * 8 + (y & 1) * 4 + (((x ^ y) >> 1) & 1) * 2 + ((y >> 1) & 1); return (float(b) + 0.5) / 16.0; }
vec3 pal(float ramp, float level) { return texelFetch(ramps, ivec2(clamp(int(floor(level)) + 1, 1, 7), int(ramp)), 0).rgb; }
vec4 airy(vec2 g) { return texture(live_air, g / vec2(48.0, 50.0)); }
float window(vec3 w) { vec2 g = w.xz - moon_dir.xz * (w.y / moon_dir.y); ivec2 p = ivec2(floor(g * vec2(PPM, PPM * SP) + 1e-3)), s = ivec2(floor(vec2(p) / vec2(276.0, 184.0))); return texelFetch(squares, ivec3(p - s * ivec2(276, 184), (s.x & 7) + (s.y & 7) * 8), 0).a; }
const vec3 TINT[7] = { vec3(1.0), vec3(1.0, 0.60, 0.25), vec3(0.25, 1.0, 0.66), vec3(1.0, 0.22, 0.22), vec3(1.0, 0.94, 0.86), vec3(0.74, 0.60, 1.0), vec3(1.0, 0.80, 0.55) };
vec3 toned(vec3 c, int kind, int st) {
	float l = dot(c, vec3(0.3, 0.59, 0.11)); float s = float(st);
	float a = kind == 1 ? 0.34 + 0.14 * s : (kind == 4 || kind == 6 ? 0.42 : 0.41 + 0.14 * s);
	return mix(c, TINT[kind] * (l * 1.16 + (kind >= 3 && kind < 5 ? 0.035 : 0.02) * s), a);
}
// colour of one pixel without reflections and air
vec3 shade(ivec2 p, vec2 vs, mat4 ip, mat4 iv, out vec3 wp, out float cls, out float wet, out float zz, out int lit, inout int rc) {
	ivec2 mx = ivec2(vs) - 1; rc++; vec3 c = texelFetch(scr, p, 0).rgb; float id = floor(c.r + 0.5); cls = floor(id / 64.0); float ramp = mod(id, 64.0) + 64.0 * floor(c.g / 8.0), lv = mod(c.g, 8.0); float bb = floor(c.b + 0.5), sub = floor(bb / 16.0), fl = mod(bb, 16.0);
	rc++; float d0 = texelFetch(dep, p, 0).r; vec4 v = ip * vec4((vec2(p) + 0.5) / vs * 2.0 - 1.0, d0, 1.0); v.xyz /= v.w; bool thr = cls == 1.0 && sub == 127.0; if (thr) { v.z -= THROUGH; sub = 126.0; } float z = -v.z; zz = z; wp = (iv * vec4(v.xyz, 1.0)).xyz; wp.y /= YS; lit = 0;
	bool ground = cls < 0.5; wet = ground ? floor(fl / 4.0) : 0.0; float open_ = ground ? mod(fl, 4.0) : 1.0; if (ground) fl = 0.0; if (cls == 13.0 && fl == 4.0) fl = 0.0;      // (4: it gives way, see figure.gdshader)
	bool line = false; float lramp = 0.0, lcls = 0.0, lsub = 0.0, best = 1e9, inner = 0.0, rim = 0.0; bool glass = cls == 14.0; bool fx = cls == 10.0 || cls == 11.0 || glass; int near = 0;
	if (!fx) {
		ivec2 of[4] = { ivec2(-1, 0), ivec2(0, -1), ivec2(1, 0), ivec2(0, 1) };
		for (int i = 0; i < 4; i++) {
			ivec2 q = clamp(p + of[i], ivec2(0), mx); rc++; vec3 nc = texelFetch(scr, q, 0).rgb; float nid = floor(nc.r + 0.5), ng = floor(nid / 64.0), ns = floor((floor(nc.b + 0.5)) / 16.0); bool nt = ng == 1.0 && ns == 127.0; if (nt) { ns = 126.0; if (cls != 1.0 && day > 0.5) { near++; continue; } if (cls != 1.0) { float zn = viewz(q, vs, ip, rc) + THROUGH; if (ground || zn < z - 0.02) { if (zn < best) { line = true; best = zn; lramp = mod(nid, 64.0) + 64.0 * floor(nc.g / 8.0); lcls = 1.0; lsub = 126.0; } } else near++; continue; } } if (ng == 13.0 && mod(floor(nc.b + 0.5), 16.0) == 4.0) continue;
			if (ng != cls || (ns != sub && !ground)) {
				if (ng > 0.5 && ng != 10.0 && ng != 11.0 && ng != 14.0) { float zn = viewz(q, vs, ip, rc) + (nt ? THROUGH : 0.0); if ((zn < z - 0.02 || ground) && zn < best) { line = true; best = zn; lramp = mod(nid, 64.0) + 64.0 * floor(nc.g / 8.0); lcls = ng; lsub = ns; } if (i < 2 && zn > z) rim += 0.5; }
				else if (i < 2 && ng < 0.5) rim += 0.5;
			} else if (cls > 0.5 && cls < 21.5) { float zn = viewz(q, vs, ip, rc) + (nt ? THROUGH : 0.0); if (zn < z - (cls < 12.5 ? 0.10 : 0.22)) inner = 1.0; }
		}
	}
	bool mine = line && lcls == 1.0 && lsub == 126.0;      // (at night a whole line round him where he is seen; the red one is for where he is not)
	if (cls > 1.5 && !fx && near < 3 && !unlined && !(mine && near == 0)) {      // the outline of the local warden on whoever or whatever covers him
		int cor = 0; if (near == 0) { rc += 4; for (int i = 0; i < 4; i++) { vec3 nc = texelFetch(scr, clamp(p + ivec2((i & 1) * 2 - 1, (i & 2) - 1), ivec2(0), mx), 0).rgb; if (floor(nc.r / 64.0) == 1.0 && floor(floor(nc.b + 0.5) / 16.0) == 127.0) cor++; } }
		// (On straw and pale stone a dark red is seen, elsewhere the bright one.)
		if (near > 0 || cor > 1) { rc++; return dot(pal(ramp, clamp(lv, 0.0, 6.9)), vec3(0.3, 0.59, 0.11)) > 0.42 ? vec3(0.36, 0.02, 0.07) : hero_shape; }
	}
	if (fx && !unlined) {      // the local warden against effects: a dark line where he is seen, a pale one where they cover him
		int hid = 0, cor = 0; bool vis = false;
		for (int i = 0; i < 4; i++) {
			ivec2 o1 = i < 2 ? ivec2(i * 2 - 1, 0) : ivec2(0, i * 2 - 5); rc++; vec3 nc = texelFetch(scr, clamp(p + o1, ivec2(0), mx), 0).rgb; if (floor(nc.r / 64.0) != 1.0) continue;
			if (floor(floor(nc.b + 0.5) / 16.0) != 127.0) { vis = true; continue; }
			hid++; rc++; if (floor(texelFetch(scr, clamp(p + o1 * 2, ivec2(0), mx), 0).r / 64.0) == 1.0 && hid + int(vis) < 3) { vec3 n2 = texelFetch(scr, clamp(p + o1 * 2, ivec2(0), mx), 0).rgb; if (floor(floor(n2.b + 0.5) / 16.0) != 127.0) vis = true; }
		}
		if (hid == 0 && !vis) { rc += 4; for (int i = 0; i < 4; i++) { vec3 nc = texelFetch(scr, clamp(p + ivec2((i & 1) * 2 - 1, (i & 2) - 1), ivec2(0), mx), 0).rgb; if (floor(nc.r / 64.0) == 1.0 && floor(floor(nc.b + 0.5) / 16.0) == 127.0) cor++; } }
		if (vis) return vec3(0.07, 0.05, 0.10);
		if ((hid > 0 && hid < 3) || cor > 1) return vec3(1.0, 0.94, 0.80);
	}
	bool fig = cls > 0.5 && cls < 9.5; bool own = fl > 1.5 || line;
	if (line && hero_line && lcls == 1.0) return vec3(0.96, 0.90, 0.74);
	if (mine && fl < 1.5) { rc++; return mix(texelFetch(ramps, ivec2(0, int(lramp)), 0).rgb, vec3(0.74, 0.80, 0.78), own_line * (1.0 - day)); }
	if (own) { rc++; lit = fl > 1.5 ? 9 : 0; return line ? texelFetch(ramps, ivec2(0, int(lramp)), 0).rgb : pal(ramp, lv); }
	float gr = ramp, gl = lv; if (glass) { ground = true; open_ = 1.0; ramp = sky_ramp; lv = 4.0; }      // a picture in the water: the water itself, with somebody in it
	vec3 wn = vec3(0.0, 1.0, 0.0); if (!ground) { rc++; wn = normalize(mat3(iv) * (texelFetch(nrm, p, 0).rgb * 2.0 - 1.0)); }
	// pools of light
	float k[7] = { 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0 }; ivec2 tl = p / 16;
	for (int h = 0; h < 2; h++) {
		rc++; ivec4 li = ivec4(texelFetch(tiles, ivec2(tl.x * 2 + h, tl.y), 0) * 255.0 + 0.5); if (li.x == 255) break;
		for (int j = 0; j < 4; j++) {
			int i = li[j]; if (i == 255) break;
			rc += 2; vec4 lp = texelFetch(lights, ivec2(i, 0), 0), lc = texelFetch(lights, ivec2(i, 1), 0);
			vec3 d = lp.xyz - wp; float r = length(d * vec3(1.0, 0.8, 1.0)) / lp.w; if (r > 1.0) continue;
			float s = lc.x * (1.0 - r * r) * (ground ? 1.0 : clamp(dot(wn, normalize(d)) * 0.75 + 0.38, 0.0, 1.0));
			if (wp.y < 0.35) for (int b = 0; b < int(lc.z); b++) {        // figures cut wedges out of the pool
				rc++; vec4 f = texelFetch(lights, ivec2(i, 2 + b), 0); vec2 ab = wp.xz - lp.xz; float t = dot(f.xy - lp.xz, ab) / max(dot(ab, ab), 1e-4); if (t < 0.12 || t > 0.985) continue;
				float e = length(lp.xz + ab * t - f.xy); if (e < f.z * (0.75 + 0.9 * (1.0 - t)) && mix(lp.y, 0.0, t) < f.w && distance(wp.xz, f.xy) > f.z * 0.35) { s *= 0.12; break; }
			}
			k[int(lc.y)] += s;
		}
	}
	if (day > 0.5) for (int i = 0; i < 7; i++) k[i] *= i == 6 || i == 3 ? 0.0 : (i == 2 ? 0.8 : (dawn > 0.5 || roofed > 0.5 ? 1.0 : 0.5));
	ivec2 wpix = p + ivec2(org); float cut = ground ? bayer(wpix) * 0.24 + 0.38 : 0.5; int st = 0, kind = 0;
	for (int i = 1; i < 7; i++) { int q = clamp(int(floor(k[i] + cut)), 0, i == 2 ? 4 : 3); if (q > st) { st = q; kind = i; } }
	if (outward && cls == 13.0 && ramp == ink_ramp) st = 0;      // the dark behind an arch or a broken wall is no wall: no lamp is seen on it
	rc++; float mo = moon > 0.0 ? window(wp) * open_ * moon * (ground ? 1.0 : clamp(dot(wn, moon_dir) * 1.4 + 0.75, 0.0, 1.0)) : 0.0; bool moonlit = mo > 0.5;
	if (day > 0.5) {
		float lv_in = lv; bool by = false; bool leaf = cls > 22.5; if (leaf) moonlit = moon > 0.5; bool pool = wet > 1.5 || glass;
		if (ground) {
			lv = (moonlit ? lv + 0.35 : lv * 0.74 - 0.35) + float(st) * 0.8 - dim * 1.6;
			// straw on straw: the ground next to a figure is a good step darker, a second line outside the black one
			rc += 4; for (int i = 0; i < 4; i++) { ivec2 o2 = ivec2((i & 1) * 4 - 2, 0); if (i > 1) o2 = o2.yx; float nc = floor(floor(texelFetch(scr, clamp(p + o2, ivec2(0), mx), 0).r + 0.5) / 64.0); by = by || nc == 2.0 || nc == 3.0; }
			if (by) lv = min(lv - 1.8, 2.2);
		}
		else if (fig) { lv = lv * 0.95 + (moonlit ? 0.35 + rim * 1.1 : -0.35 + rim * 0.5) + float(st) * 0.35 - dim * 1.0; if (inner > 0.0) lv = min(lv - 1.9, 1.2); }
		else { lv = (leaf ? lv : lv * 0.92 + (moonlit ? 0.35 + rim * 0.8 : -0.55 + rim * 0.3)) + float(st) * 0.5 - dim * (leaf ? 2.2 : 1.4); if (inner > 0.0) lv = min(lv - 1.6, 0.9); }
		if (ground && pool && dawn > 0.5) {      // the sky lies in the water: long flat clouds, pearl far away, violet at one's feet; depth takes the light out of it
			vec2 g = floor(wp.xz * vec2(PPM, PPM * SP)); float far = 1.0 - float(p.y) / vs.y; vec2 m = vec2((g.x + tick * 0.35) / 230.0, g.y / 30.0);
			float n = vnoise(m) * 0.55 + vnoise(m * vec2(2.3, 2.1) + 11.0) * 0.30 + vnoise(m * vec2(6.0, 4.0) + 3.0) * 0.15; float deep_ = 1.0 - (lv_in - 1.0) / 5.0;
			float s = 3.1 + far * 1.5 + (n - 0.5) * 4.6 - max(deep_, -0.25) * 1.55 + (bayer(ivec2(g)) - 0.5) * 0.30 - dim * 1.6;
			float r0 = floor(g.y / 3.0), h = hash1(vec2(floor((g.x + hash1(vec2(r0, 5.0)) * 90.0 + floor(tick * 0.35)) / 46.0), r0)); float x = mod(g.x + hash1(vec2(r0, 5.0)) * 90.0 + floor(tick * 0.35), 46.0);
			if (mod(g.y, 3.0) < 1.0 && x < 8.0 + h * 30.0 && h > 0.72) s += h > 0.86 ? 1.0 : -0.9;      // the lightest breath of wind
			lv = clamp(s, 0.4, 6.9) + float(st) * 0.4; if (by) lv = min(lv, 1.6);
		}
		if (ground && wet > 1.5 && dawn < 0.5) {      // running water: short glints go down with it, each lane at its own pace
			vec2 g = floor(wp.xz * vec2(PPM, PPM * SP)); float c = floor((g.x + 2.0 * sin(g.y * 0.07)) / 3.0), h = hash1(vec2(c, 3.0)), y = g.y - floor(tick * (0.8 + 1.4 * h)) + h * 90.0;
			if (h > 0.30 && mod(y, 58.0) < 4.0 + 13.0 * h && hash1(vec2(c, floor(y / 58.0))) > 0.62) lv += moonlit ? 1.2 : 0.7;
		}
		rc++; vec3 c0 = pal(ramp, clamp(lv, 0.0, 6.9)), c1 = c0; float g = dot(c0, vec3(0.36, 0.52, 0.12)); lit = max(st, moonlit ? 1 : 0);
		if (dawn > 0.5) c1 = ground && pool ? c0 : mix(c0, (fig ? vec3(1.0, 0.93, 0.95) : vec3(1.02, 0.90, 0.96)) * g, fig ? 0.10 : 0.18);
		else if (moonlit) c1 = mix(c0, moon_tint * g * 1.12, 0.16); else if (roofed > 0.5) c1 = mix(c0, vec3(1.12, 0.78, 0.46) * g, fig ? 0.12 : 0.42) * (fig ? 1.0 : 0.88); else c1 = mix(c0, vec3(0.70, 0.74, 1.18) * g, fig ? (ramp == skin_ramps.x || ramp == skin_ramps.y ? 0.05 : 0.18) : 0.34);      // the sky fills the shade
		if (st > 0) c1 = mix(c1, toned(c0, kind, fig && kind == 2 ? 1 : st), fig && kind == 2 ? 0.35 : 0.6);      // whoever stands in our light keeps his colours
		if (glass) { rc++; c1 = mix(pal(gr, gl), c1, 0.30) * vec3(0.80, 0.84, 0.98); }
		if (dim > 0.0) c1 *= mix(vec3(1.0), vec3(0.62, 0.66, 0.86), dim);
		if (fig && dim > 0.5 && rim > 0.0) c1 = mix(c1, vec3(0.57, 0.95, 0.64), 0.70);
		return c1;
	}
	if (glass) { rc++; return pal(gr, gl * 0.8) * vec3(0.66, 0.76, 0.92); }
	if (ground) { bool pool = wet > 1.5; lv = (pool ? lv * 0.8 : lv * 0.66) - dim * 0.5; if (moonlit) lv += pool ? 0.6 : 1.7 + lv * 0.28; else if (mo > 0.2) lv += pool ? 0.2 : 0.75; lv += float(st) * (pool ? 0.45 : 0.98); if (st == 0) lv -= gloom * 1.5; }
	else if (fig) { lv = lv * 0.90 + (cls < 1.5 ? 0.35 : 0.1) - dim * 0.9 + rim * 1.0 + float(st) * (dim > 0.5 ? 0.62 : 0.36); if (moonlit) lv += 0.5; if (st == 0) lv -= gloom * 1.0; if (inner > 0.0) lv = min(lv - 1.9, 1.2); }
	else { lv = lv * 0.66 - dim * 0.7 + rim * 0.7 + float(st) * 0.8; if (moonlit) lv += 1.0; if (st == 0) lv -= gloom * 1.4; if (inner > 0.0) lv = min(lv - 1.6, 0.9); }
	if (ground && wet > 1.5 && gloom < 0.5) {      // the night sky lies in it, in long flat strips that hardly move: water, not a hole
		vec2 g = floor(wp.xz * vec2(PPM, PPM * SP)); float n = vnoise(vec2((g.x + tick * 0.22) / 38.0, g.y / 5.5)) * 0.62 + vnoise(vec2((g.x - tick * 0.15) / 15.0, g.y / 2.6) + 11.0) * 0.38;
		lv += (n > 0.66 ? 2.6 : (n > 0.55 ? 1.5 : (n > 0.44 ? 0.7 : 0.2))) * (moonlit ? 1.25 : 0.85) * (1.0 - gloom) * (1.0 - 0.7 * dim);
	}
	rc++; vec3 raw = pal(ramp, clamp(lv, 0.0, 6.9)), o = raw; lit = max(st, moonlit ? 1 : 0);
	if (st > 0) o = toned(o, kind, fig ? min(max(st - 1, 0), kind == 2 ? 1 : 9) : st); else if (moonlit) o = mix(o, moon_tint * dot(o, vec3(0.38, 0.55, 0.15)), fig && (ramp == skin_ramps.x || ramp == skin_ramps.y) ? 0.10 : 0.40);      // (a face stays warm)
	if (ground && wet > 1.5 && st > 0) {      // a lamp over standing water: the water keeps its colour, small waves carry the light in short dashes
		ivec2 g = ivec2(floor(wp.xz * vec2(PPM, PPM * SP))); float r0 = float(g.y / 3), h = hash1(vec2(r0, 7.0)), x = mod(float(g.x) + h * 90.0 + floor(tick * 0.25) * (h > 0.5 ? 1.0 : -1.0), 34.0);
		bool dash = g.y % 3 == 0 && x < 5.0 + 13.0 * hash1(vec2(r0, 3.0)) && hash1(vec2(r0, floor((float(g.x) + h * 90.0) / 34.0))) < 0.18 + 0.16 * float(st);
		o = mix(raw * 1.25, o, 0.35); if (dash) o = mix(o, toned(vec3(0.62, 0.60, 0.50), kind, st), 0.22 + 0.16 * float(st));
	}
	if (fig && st > 0) o = mix(o, raw, cls < 1.5 ? 0.70 : 0.45);
	if (fig && dim > 0.5 && rim > 0.0) o = mix(o, vec3(0.57, 0.95, 0.64), 0.70);      // the spell draws a bright edge
	return o;
}
void fragment() {
	int rc = 0; ivec2 p = ivec2(FRAGCOORD.xy); vec3 wp; float cls, wet, z; int lit;
	// a pixel of the second drawing that lies on somebody else: one in four stays, the others show the one in front again
	ivec2 at = p; bool dot_ = false; rc++; vec3 c0 = texelFetch(scr, p, 0).rgb;
	if (floor(c0.r / 64.0) == 1.0 && floor(floor(c0.b + 0.5) / 16.0) == 127.0) {
		ivec2 l = max(p - ivec2(1, 0), ivec2(0)), r = min(p + ivec2(1, 0), ivec2(VIEWPORT_SIZE) - 1); rc += 2;
		if (floor(texelFetch(scr, l, 0).r / 64.0) != 1.0 && floor(texelFetch(scr, r, 0).r / 64.0) != 1.0) { at = l; ivec2 g = p + ivec2(org); dot_ = (g.y & 1) == 0 && ((g.x + g.y) & 3) == 1; }
	}
	if (review) { rc++; float cl = floor(c0.r / 64.0), su = floor(floor(c0.b + 0.5) / 16.0); vec3 m = vec3(cl == 1.0 && su == 127.0 ? 1.0 : 0.0, cl == 10.0 && su == 1.0 ? 1.0 : 0.0, cl / 32.0); ALBEDO = mix(m / 12.92, pow((m + 0.055) / 1.055, vec3(2.4)), step(vec3(0.04045), m)); }
	else {
	vec3 o = shade(at, VIEWPORT_SIZE, INV_PROJECTION_MATRIX, INV_VIEW_MATRIX, wp, cls, wet, z, lit, rc);
	if (dot_) { o = hero_shape; lit = 9; }
	ivec2 w = p + ivec2(org); bool pool = wet > 1.5;
	if (reflections && lit < 9 && wet > 0.5 && (pool || (w.y & 1) == 0)) {
		// wet stone: march up the screen along the mirrored ray (heights are stretched by YS, so the mirror is exact in the stretched world)
		float hr = hash1(vec2(floor(float(w.y) / 2.0), 3.0 + floor(tick / 3.0))); int jx = pool ? (hr > 0.62 ? 1 : (hr < 0.30 ? -1 : 0)) : 0;
		float dash = hash1(vec2(floor(float(w.x) / 5.0 + hash1(vec2(float(w.y), 9.0)) * 7.0), float(w.y)));
		bool may = true; if (masked) { rc++; may = texelFetch(mirror, at / 16, 0).r > 0.5; }
		if (may && (pool || dash > 0.36)) for (int k = 2; k < 132; k += (k < 40 ? 1 : 2)) {
			ivec2 q = ivec2(p.x + jx, p.y - k); if (q.y < 0) break;
			rc++; float g = floor(floor(texelFetch(scr, q, 0).r + 0.5) / 64.0); if (g < 0.5 || (!pool && g == 10.0)) continue;
			float s = float(k) / (PPM * 2.0 * SP * CP); float ez = z + s * (CP * CP - SP * SP); float zq = viewz(q, VIEWPORT_SIZE, INV_PROJECTION_MATRIX, rc);
			if (zq < ez + 0.12 && zq > ez - 0.75) {
				vec3 w2; float c2, t2, z2; int l2; vec3 c = shade(q, VIEWPORT_SIZE, INV_PROJECTION_MATRIX, INV_VIEW_MATRIX, w2, c2, t2, z2, l2, rc);
				if (pool) o = dawn > 0.5 ? mix(c, o, 0.34) * vec3(0.86, 0.84, 0.94) : c * vec3(0.66, 0.74, 0.86) + vec3(0.01, 0.015, 0.03);
				else if (dot(c, vec3(0.3, 0.59, 0.11)) > 0.46 && dim < 0.5 && dash > 0.36 + 0.006 * float(k)) o = mix(o, c, 0.55);
				break;
			}
		}
	}
	if (cls != 10.0 && lit < 9) {
		if (shafts && moon > 0.0) {     // window light between the pixel and the eye, summed beforehand along the line of sight; two flat steps
			rc++; vec4 a = airy(vec2(wp.x, wp.z - wp.y * YS * CP / SP)); float y = wp.y / 1.2;
			float s = y < 1.0 ? mix(a.r, a.g, clamp(y, 0.0, 1.0)) : (y < 2.0 ? mix(a.g, a.b, y - 1.0) : a.b * clamp(3.2 - y, 0.0, 1.0));
			float e = s * moon + (bayer(w) - 0.5) * 0.035; o += shaft_color * (e > 0.27 ? 2.0 : (e > 0.13 ? 1.0 : 0.0));
		}
		if (bank.y > 0.0 && wp.z < bank.z - 0.4 && wp.y < 2.0 && abs(wp.x - bank.x) < bank.y + 9.0) {      // it lies low and even, thicker the further back; crowns stand out of it, and the first of the road is seen
			vec2 g = floor(wp.xz * vec2(PPM, PPM * SP)); float n = vnoise(vec2((g.x + tick * 0.5) / 150.0, g.y / 30.0)) * 0.65 + vnoise(vec2((g.x - tick * 0.35) / 64.0, g.y / 15.0) + 7.0) * 0.35;
			float e = smoothstep(0.2, bank.w * 1.5, bank.z - wp.z) * smoothstep(bank.y + 9.0, bank.y - 1.0, abs(wp.x - bank.x)) * (1.0 - smoothstep(0.7, 2.0, wp.y)) * (0.64 + 0.34 * n);
			o = mix(o, vec3(0.80, 0.78, 0.76), floor(e * 9.0 + bayer(w)) / 9.0);
		}
		if (day > 0.5) {       // the land fades into bright haze behind the edge
			rc++; float far = airy(wp.xz).a; float e = far + (bayer(w) - 0.5) * 0.10; o = mix(o, fog_color, e > 0.62 ? 0.42 : (e > 0.40 ? 0.26 : (e > 0.20 ? 0.12 : 0.0)));
		}
		if ((day < 0.5 || dawn > 0.5) && wp.y < 1.1) {      // fog: long low strips with ragged ends, thick at the walls, none in the open middle
			rc++; float far = airy(wp.xz).a;
			vec2 g = floor(wp.xz * vec2(PPM, PPM * SP)); vec2 m = vec2((g.x - floor(tick * 0.5)) / 96.0, (g.y - wp.y * 26.0) / 11.0); float n = vnoise(m) * 0.70 + vnoise(m * vec2(2.7, 1.7) + 7.0) * 0.30;
			float q = n + far * 0.34 - 0.86 - wp.y * 0.34 - 0.05 * dawn; int ms = q > 0.10 ? 2 : (q > 0.0 ? 1 : 0); if (ms == 0 && q > -0.02 && ((w.x + w.y) & 1) == 0) ms = 1;
			if (ms > 0) o = mix(o, (fog_color + (lit > 0 && dawn < 0.5 ? o * 0.30 : vec3(0.0))) * (1.0 - 0.45 * dim), (ms == 2 ? 0.50 : 0.28) * (1.0 - 0.35 * dawn));
		}
	}
	o = clamp(o, vec3(0.0), vec3(1.0)); if (count) o = vec3(min(float(rc), 255.0) / 255.0);
	ALBEDO = mix(o / 12.92, pow((o + 0.055) / 1.055, vec3(2.4)), step(vec3(0.04045), o));
	}
}
