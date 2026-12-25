shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_disabled, fog_disabled;
#include "common.gdshaderinc"
// The painted floor (one texel is one pixel of the screen) and marks on it: a mark draws the same floor again, darker, inside an ellipse.
uniform sampler2D map : filter_nearest, repeat_disable;   // R ramp, G level*32, B wetness
uniform bool live = false; uniform sampler2DArray squares : filter_nearest, repeat_disable;   // the same, painted in the game: 8 x 8 squares round the camera
uniform vec4 rect;      // x0 z0 width depth, metres
uniform bool mark = false;
uniform float flow = 0.0;    // 1 = open water that runs towards +z
uniform float tick = 0.0;
// where the sea comes and goes: tide_map R = level from which a place is under water, G = from which it is deep, 1 = never
uniform bool sea = false; uniform sampler2D tide_map : filter_linear, repeat_disable; uniform float tide = 0.0; uniform float dry_line = 0.0; uniform float turning = 0.0;
uniform float sky_ramp = 0.0; uniform float foam_ramp = 0.0; uniform float soft_light = 0.0;    // 1 = light from the whole sky, no shadows
varying vec3 wp; varying vec2 q; varying flat vec4 cu;
void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; q = VERTEX.xz * 2.0; cu = INSTANCE_CUSTOM;
}
void light() { if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += vec3(step(0.5, ATTENUATION)); }
void fragment() {
	float down = 0.0; float open_ = 1.0;
	if (mark) { float r = length(q); if (r > 1.0) discard; down = r < 0.62 ? cu.x : cu.x * 0.55; open_ = 0.0; }
	vec2 uv = (wp.xz - rect.xy) / rect.zw; vec4 m;
	if (live) { ivec2 p = ivec2(floor(wp.xz * vec2(PPM, PPM * SP) + 1e-3)), s = ivec2(floor(vec2(p) / vec2(276.0, 184.0))); m = texelFetch(squares, ivec3(p - s * ivec2(276, 184), (s.x & 7) + (s.y & 7) * 8), 0); }
	else m = texelFetch(map, ivec2(floor(uv * vec2(textureSize(map, 0)))), 0);
	float lv = m.g * 255.0 / 32.0;
	if (flow > 0.5 && m.b > 0.9 && !mark) {      // short bright strokes drift down the brook, more of them where it is shallow
		vec2 g = floor(wp.xz * vec2(PPM, PPM * SP)); g.x += floor(sin(wp.z * 1.3 + tick * 0.05) * 3.0); vec2 c = vec2(floor(g.x / 13.0), floor((g.y - floor(tick * (0.9 + 0.5 * hash1(vec2(floor(g.x / 13.0), 3.0)))) ) / 7.0));
		float h = hash1(c); vec2 f = vec2(mod(g.x, 13.0), mod(g.y - floor(tick * (0.9 + 0.5 * hash1(vec2(c.x, 3.0)))), 7.0)); float w = 3.0 + floor(h * 40.0) - floor(h * 4.0) * 10.0;
		if (h < (lv > 3.9 ? 0.34 : 0.13) && f.y < 1.0 && f.x < w) lv = min(lv + 1.8, 6.0); else if (h > 0.80 && f.y < 1.0 && f.x < 11.0) lv -= 0.8;
	}
	float ramp = floor(m.r * 255.0 + 0.5), wet = floor(m.b * 2.0 + 0.5);
	if (sea && !(mark && cu.x < 0.0)) {
		vec4 t = texture(tide_map, uv); vec2 g = floor(wp.xz * vec2(PPM, PPM * SP));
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
