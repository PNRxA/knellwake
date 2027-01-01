shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
#include "warned.gdshaderinc"
// The Pouring: what was in the bowl runs out in a ring. A low dark wave with a pale rim that really stands up from the floor (its height is
// searched along the line of sight), veins that glow faintly, and behind it a wet film that dries from its edges inwards.
instance uniform float front = 1.0; instance uniform float size = 6.0; instance uniform float ramp = 52.0; instance uniform float foam = 57.0;
instance uniform float gone = 0.0; instance uniform float feast = 0.0; instance uniform float cool = 0.0; instance uniform float quiet = 0.0; instance uniform float dry = 0.0; instance uniform float seed = 0.0;
// Two waves that run together are one: where this one is inside the `other` (metres from its own middle; none: 0), or goes `under` a Feast, it has no pale rim.
instance uniform vec2 other = vec2(0.0); instance uniform float under = 0.0;
uniform float tick = 0.0;
varying vec2 q; varying vec2 wpx; varying vec3 flat_;
void vertex() { q = VERTEX.xz * 2.0 * size; vec3 w = (MODEL_MATRIX * vec4(VERTEX.x * 2.0 * size, 0.0, VERTEX.z * 2.0 * size, 1.0)).xyz; w.y *= YS; wpx = (mat3(VIEW_MATRIX) * w).xy * PPM; VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; VERTEX.z += 0.035; flat_ = VERTEX; NORMAL = vec3(0.0, SP, CP); }
float vn(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(hash1(i), hash1(i + vec2(1, 0)), f.x), mix(hash1(i + vec2(0, 1)), hash1(i + vec2(1, 1)), f.x), f.y); }
// how far behind the front a place lies: tongues run ahead, bays stay back
float behind(vec2 p) {
	float r = length(p); vec2 o = p / max(r, 0.01); float far = min(front * 0.10, 0.34);
	return front + far * ((vn(o * 4.0 + seed) - 0.5) * 1.6 + (vn(o * 11.0 + seed + 7.0) - 0.5) * 1.1) - r;
}
// (`quiet`: of a friend, or only a splash: lower, half of its pixels, a darker rim, and it dries sooner)
float tall(float d) {
	float h = smoothstep(0.0, 0.20, d) * (1.0 - smoothstep(0.26, 1.15, d));
	if (feast > 0.5) h = max(h, 0.62 * smoothstep(1.25, 1.55, d) * (1.0 - smoothstep(1.6, 2.7, d)));
	return h * (feast > 0.5 ? 0.62 : 0.40) * (1.0 - gone) * min(front * 1.2, 1.0) * (1.0 - 0.35 * clamp(front / size, 0.0, 1.0)) * (1.0 - 0.5 * quiet);
}
void fragment() {
	DEPTH = FRAGCOORD.z;
	float h = 0.0, d = behind(q); vec2 p = q; float top = (feast > 0.5 ? 0.62 : 0.40) * (1.0 - gone);
	// (what stands nearest to the eye is met first)
	if (gone < 1.0 && d > -1.3 && d < 4.0) for (int i = 10; i > 0; i--) {
		float y = top * (float(i) - 0.5) / 10.0; vec2 s = q + vec2(0.0, y * YS * CP / SP); float e = behind(s);
		if (tall(e) >= y) { h = y; d = e; p = s; break; }
	}
	float r = length(p); if (d < 0.0 || r > size) discard;
	vec2 g = floor(wpx + 0.01); float bay = mod(g.x + g.y * 2.0, 4.0) / 4.0;
	float cls = 10.0, lv, of = ramp, fl = 2.0;
	float lace = vn(p * 5.5 + seed), vein = abs(vn(p * vec2(2.6, 3.4) - normalize(p + 0.001) * front * 0.7 + seed) - 0.5);
	float wave = feast > 0.5 ? 2.9 : 1.35;
	if (d < wave && gone < 1.0) {
		float slope = (tall(d + 0.05) - tall(d - 0.05)) * 10.0;      // over 0: the face that runs ahead
		float lit = dot(normalize(p + 0.001), vec2(-0.55, -0.83)) * slope;      // light from the top left, as for every figure
		lv = 0.5 + h * 1.5 + lit * 0.5;
		if (vein < 0.022) lv = 3.6 - d * 0.6; else if (vein < 0.06) lv = max(lv, 2.0 - d * 0.3);
		// the rim: a thread of light at the very front, torn; behind the crest a second, thinner lace that runs back in strings
		float rim = (feast > 0.5 ? 0.075 : 0.055) + 0.06 * smoothstep(0.45, 0.8, lace);
		float strings = abs(vn(p * vec2(7.0, 7.0) + seed * 3.0) - 0.5); float ridge = feast > 0.5 ? 0.26 : 0.22;
		float shown = 0.0;
		if (d < rim) shown = d < rim * 0.6 ? 6.3 : 4.8;
		else if (feast < 0.5 && abs(d - ridge) < 0.045 && lace > 0.40) shown = 5.4;
		else if (quiet < 0.1 && d < (feast > 0.5 ? 0.50 : 0.80) && strings < 0.05 - 0.05 * d) shown = (feast > 0.5 ? 4.2 : 5.0) - d * 2.6;
		float sunk = dot(other, other) > 0.01 ? max(under, smoothstep(0.1, 0.7, front - length(p - other))) : under;
		bool crest = shown > 0.0 && sunk < 0.9;
		if (crest) { of = foam; lv = mix(shown, 2.0, sunk); } else if (shown > 4.0) lv = max(lv, 2.6);      // (a dark seam is left of it)
		lv -= cool * (crest ? 1.2 : 0.2) + quiet * (crest ? 1.5 : 0.0);
		if (quiet > 0.1 && !crest && mod(g.x + g.y, 2.0) < 0.5) cls = 22.0;
		if (d > wave - 0.7 && bay > (wave - d) / 0.7) cls = 22.0;
		if (gone > 0.0 && hash1(wpx / 2.0) < gone * (crest ? 0.7 : 1.2)) cls = 22.0;
	} else cls = 22.0;
	if (cls > 20.0) {
		float wet = vn(p * 1.5 + seed + 3.0) * 0.62 + vn(p * 4.3 + seed) * 0.38, need = 0.41 + dry * 0.50 + quiet * 0.10 + 0.05 * r / size;
		if (wet < need) discard;
		h = 0.0; cls = 10.0; of = ramp;      // (no line round it: that would fill the gaps between its pixels)
		 lv = wet < need + 0.02 ? 1.7 : 0.6; if (wet > need + 0.05 && lace > 0.70 && vein < 0.06) lv = 3.4;
		// (inside only every other pixel: the floor is seen through it)
		if (lv < 1.0 && (mod(g.x + g.y, 2.0) < 0.5 || (dry > 0.45 && mod(g.y, 4.0) < 1.5))) discard;
		if (dry > 0.7 && bay < (dry - 0.7) * 3.2) discard;
	}
	if (on_rim(flat_, INV_VIEW_MATRIX, FRAGCOORD.xy)) discard;
	DEPTH = FRAGCOORD.z + abs(PROJECTION_MATRIX[2][2]) * h * YS / SP;
	NORMAL = vec3(0.0, SP, CP); ALBEDO = pack(cls, 0.0, of, clamp(lv, 0.4, 7.0), fl);
}
