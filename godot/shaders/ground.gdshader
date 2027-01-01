shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_disabled, fog_disabled;
#include "common.gdshaderinc"
// The painted floor (one texel is one pixel of the screen) and marks on it: a mark draws the same floor again, darker, inside an ellipse.
uniform sampler2DArray squares : filter_nearest, repeat_disable;   // R ramp, G level*32, B wetness: 8 x 8 squares round the camera, painted in the game
uniform vec4 rect;      // x0 z0 width depth, metres
uniform bool mark = false;
uniform float flow = 0.0;    // 1 = open water that runs towards +z
uniform float tick = 0.0;
// where the sea comes and goes: tides R = level from which a place is under water, G = from which it is deep, 1 = never
uniform bool sea = false; uniform sampler2DArray tides : filter_linear, repeat_disable; uniform float tide = 0.0; uniform float dry_line = 0.0; uniform float turning = 0.0;
uniform float sky_ramp = 0.0; uniform float foam_ramp = 0.0; uniform float soft_light = 0.0;    // 1 = light from the whole sky, no shadows
// a brook that stands over its ford: the bed there x0 z0 x1 z1, how far the water has come 0..1, its ramp and that of its foam
uniform vec4 spill = vec4(0.0); uniform float spill_k = 0.0; uniform float water_ramp = 0.0; uniform float white_ramp = 0.0;
varying vec3 wp; varying vec2 q; varying flat vec4 cu;
void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; q = VERTEX.xz * 2.0; cu = INSTANCE_CUSTOM;
}
float vn(vec2 p) { vec2 i = floor(p), f = fract(p); f = f * f * (3.0 - 2.0 * f); return mix(mix(hash1(i), hash1(i + vec2(1, 0)), f.x), mix(hash1(i + vec2(0, 1)), hash1(i + vec2(1, 1)), f.x), f.y); }
vec4 cell(ivec2 p) { ivec2 s = ivec2(floor(vec2(p) / vec2(276.0, 184.0))); return texelFetch(squares, ivec3(p - s * ivec2(276, 184), (s.x & 7) + (s.y & 7) * 8), 0); }
// lines that go down with the current, each lane at its own pace: 0 none, else 0..1 from the tail to the head
float lane(vec2 g, float w, float pace, float every, float len, float some) {
	float c = floor((g.x + 2.0 * sin(g.y * 0.06 + g.x * 0.02)) / w), h = hash1(vec2(c, 7.0)), y = g.y - floor(tick * pace * (0.7 + 0.6 * h)) + h * 211.0, n = floor(y / every);
	float l = len * (0.4 + 0.6 * hash1(vec2(n, c))), f = mod(y, every);
	return hash1(vec2(c, n + 3.0)) < some && mod(g.x + 2.0 * sin(g.y * 0.06 + g.x * 0.02), w) < 1.0 && f < l ? (f + 1.0) / l : 0.0;
}
// inside of the flood: metres from its edge
float flooded(vec2 w) {
	float a = 0.32 * sin(w.x * 1.7 + 1.6 * sin(w.x * 0.6)) + 0.12 * sin(w.x * 5.1 + tick * 0.12), b = 0.5 * sin(w.x * 1.1 + 2.0) + 0.2 * sin(w.x * 3.7 - tick * 0.09);
	return min(min(w.x - spill.x, spill.z - w.x) + 1.6, min(min(w.y - spill.y + a, spill.w - w.y + b), spill_k * (spill.w - spill.y + 1.5) - (w.y - spill.y) + a * 2.0));
}
void light() { if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += vec3(step(0.5, ATTENUATION)); }
void fragment() {
	float down = 0.0; float open_ = 1.0;
	if (mark) { float r = length(q); if (r > 1.0) discard; down = r < 0.62 ? cu.x : cu.x * 0.55; open_ = 0.0; }
	ivec2 p = ivec2(floor(wp.xz * vec2(PPM, PPM * SP) + 1e-3)), s = ivec2(floor(vec2(p) / vec2(276.0, 184.0))); vec4 m = texelFetch(squares, ivec3(p - s * ivec2(276, 184), (s.x & 7) + (s.y & 7) * 8), 0);
	float lv = m.g * 255.0 / 32.0;
	float ramp = floor(m.r * 255.0 + 0.5), wet = floor(m.b * 2.0 + 0.5); vec2 g0 = floor(wp.xz * vec2(PPM, PPM * SP)); bool over = false;
	if (spill_k > 0.0 && !(mark && cu.x < 0.0)) {
		float d = flooded(wp.xz); bool stone = m.b < 0.9 && ((wp.x > spill.x + 1.3 && wp.x < spill.z - 1.3) || (cell(p + ivec2(42, 0)).b > 0.9 && cell(p - ivec2(42, 0)).b > 0.9));
		if (d > 0.0 && (m.b > 0.9 || stone)) {
			// deep and fast: the stones are under it, and it breaks white over them; the bank stays where it is
			over = true; ramp = water_ramp; wet = 2.0; down *= 0.4; float rag = hash1(vec2(floor(g0.x / 3.0), g0.y - floor(tick * 2.0))); float deep = vn(vec2(g0.x, g0.y * 0.55 - floor(tick * 3.0) * 0.55) / 17.0); lv = deep > 0.62 ? 2.9 : (deep < 0.34 ? 1.6 : 2.1);
			float a = lane(g0, 5.0, 4.6, 46.0, 34.0, 0.62), b = lane(g0 + vec2(2.0, 90.0), 7.0, 6.2, 64.0, 26.0, 0.42); if (a > 0.0) lv = 3.3 + a; if (b > 0.0) { ramp = white_ramp; lv = 3.6 + 2.6 * b; wet = 0.0; }
			bool wake = false; for (int k = 2; k < 10; k += 3) { vec4 u = cell(p - ivec2(int(2.0 * sin(float(k) + tick * 0.6)), k)); wake = wake || (u.b < 0.9 && rag > 0.44 + 0.05 * float(k)); }
			bool shore = false; for (int k = -1; k <= 1; k += 2) { vec4 u = cell(p + ivec2(k * (2 + int(rag * 3.0)), 0)); float x = wp.x + float(k) * 0.1; shore = shore || (u.b < 0.9 && !(x > spill.x + 0.7 && x < spill.z - 0.7)); }
			if (wake || shore || (d < 0.05 + 0.10 * rag && wp.z < spill.w - 1.5) || (d < 0.5 && rag > 0.86 + 0.3 * d)) { ramp = white_ramp; lv = wake || shore ? 6.0 : 5.0; wet = 0.0; }
		}
	}
	if (flow > 0.5 && !over && m.b > 0.9 && !mark) { bool fast = lv > 3.9; float a = lane(g0, 6.0, fast ? 3.0 : 1.5, 58.0, fast ? 22.0 : 30.0, fast ? 0.46 : 0.34); if (a > 0.0) lv = min(lv + 0.5 + 0.9 * a, 6.2); }
	if (flow > 0.5 && !over && m.b > 0.9 && !mark) {      // short bright strokes drift down the brook, more of them where it is shallow
		vec2 g = floor(wp.xz * vec2(PPM, PPM * SP)); g.x += floor(sin(wp.z * 1.3 + tick * 0.05) * 3.0); vec2 c = vec2(floor(g.x / 13.0), floor((g.y - floor(tick * (0.9 + 0.5 * hash1(vec2(floor(g.x / 13.0), 3.0)))) ) / 7.0));
		float h = hash1(c); vec2 f = vec2(mod(g.x, 13.0), mod(g.y - floor(tick * (0.9 + 0.5 * hash1(vec2(c.x, 3.0)))), 7.0)); float w = 3.0 + floor(h * 40.0) - floor(h * 4.0) * 10.0;
		if (h < (lv > 3.9 ? 0.34 : 0.13) && f.y < 1.0 && f.x < w) lv = min(lv + 1.8, 6.0); else if (h > 0.80 && f.y < 1.0 && f.x < 11.0) lv -= 0.8;
	}
	if (sea && !(mark && cu.x < 0.0)) {
		vec2 at = wp.xz / vec2(6.0, 6.25), sq = floor(at); vec4 t = texture(tides, vec3((fract(at) * vec2(138.0, 92.0) + 1.5) / vec2(140.0, 94.0), float((int(sq.x) & 7) + (int(sq.y) & 7) * 8))); vec2 g = floor(wp.xz * vec2(PPM, PPM * SP));
		if (t.r < 0.985) {
			// it laps: a slow swell runs up the sand and back
			float n = hash1(floor(g / vec2(9.0, 3.0))); float lap = 0.010 * sin(tick * 0.16 + wp.x * 0.55 + wp.z * 0.33) + 0.006 * sin(tick * 0.27 - wp.x * 0.9);
			float c = tide + lap - t.r * 1.02 + (t.r < 0.002 ? 0.03 : 0.0); float slope = max(length(vec2(dFdx(t.r), dFdy(t.r))) * 1.02, 0.0006); float px = c / slope;
			if (c > 0.0) {
				// pale and clear where one can stand: the ripples of the sand show through; a clean step to where the current takes one
				float deep = smoothstep(-0.03, 0.02, tide - t.g); float d = clamp((tide - t.r) * 0.42, 0.0, 0.30) + deep * 0.62; float under = (lv - 3.5) * mix(0.62, 0.0, clamp(d * 1.5 + deep, 0.0, 1.0));
				ramp = sky_ramp; wet = 2.0; lv = 1.0 + 5.0 * (1.0 - d) + clamp(under, -1.0, 1.0); down *= 0.4;
				float busy = 1.0 + abs(turning) * (0.8 + 0.8 * sin(tick * 0.5)); float ragged = (hash1(floor(g / vec2(4.0, 1.0)) + floor(tick / 5.0)) - 0.4) * 1.6;
				if (t.r > 0.002 && c < 0.06) { if (px < 1.6 * busy + ragged) { ramp = foam_ramp; lv = 6.0; wet = 0.0; } else if (px > 7.0 && px < 8.2 * busy + ragged && n > 0.35) { ramp = foam_ramp; lv = 5.0; wet = 0.0; } else if (turning > 0.0 && px > 14.0 && px < 15.4 + ragged && n > 0.6) { ramp = foam_ramp; lv = 5.0; wet = 0.0; } }
			} else if (dry_line - t.r > 0.022 * (sin(wp.x * 5.1 + sin(wp.z * 4.3) * 2.0) + sin(wp.z * 9.7 + wp.x * 2.1)) + (hash1(g) - 0.5) * 0.012) { lv = max(lv - 1.2, 0.6); wet = 1.0; }    // it has just been here
		}
	}
	NORMAL = normalize((VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz); ROUGHNESS = 1.0;
	EMISSION = pack(0.0, 0.0, ramp, lv - down, wet * 4.0 + soft_light * open_); ALBEDO = vec3(0.0, 0.0, open_ * (1.0 - soft_light));
}
