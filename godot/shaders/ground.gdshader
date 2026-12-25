shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_disabled, fog_disabled;
#include "common.gdshaderinc"
// The painted floor (one texel is one pixel of the screen) and marks on it: a mark draws the same floor again, darker, inside an ellipse.
uniform sampler2D map : filter_nearest, repeat_disable;   // R ramp, G level*32, B wetness
uniform vec4 rect;      // x0 z0 width depth, metres
uniform bool mark = false;
uniform float flow = 0.0;    // 1 = open water that runs towards +z
uniform float tick = 0.0;
varying vec3 wp; varying vec2 q; varying flat vec4 cu;
void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; q = VERTEX.xz * 2.0; cu = INSTANCE_CUSTOM;
}
void light() { if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += vec3(step(0.5, ATTENUATION)); }
void fragment() {
	float down = 0.0; float open_ = 1.0;
	if (mark) { float r = length(q); if (r > 1.0) discard; down = r < 0.62 ? cu.x : cu.x * 0.55; open_ = 0.0; }
	vec2 uv = (wp.xz - rect.xy) / rect.zw; vec4 m = texelFetch(map, ivec2(floor(uv * vec2(textureSize(map, 0)))), 0);
	float lv = m.g * 255.0 / 32.0;
	if (flow > 0.5 && m.b > 0.9 && !mark) {      // short bright strokes drift down the brook, more of them where it is shallow
		vec2 g = floor(wp.xz * vec2(PPM, PPM * SP)); g.x += floor(sin(wp.z * 1.3 + tick * 0.05) * 3.0); vec2 c = vec2(floor(g.x / 13.0), floor((g.y - floor(tick * (0.9 + 0.5 * hash1(vec2(floor(g.x / 13.0), 3.0)))) ) / 7.0));
		float h = hash1(c); vec2 f = vec2(mod(g.x, 13.0), mod(g.y - floor(tick * (0.9 + 0.5 * hash1(vec2(c.x, 3.0)))), 7.0)); float w = 3.0 + floor(h * 40.0) - floor(h * 4.0) * 10.0;
		if (h < (lv > 3.9 ? 0.34 : 0.13) && f.y < 1.0 && f.x < w) lv = min(lv + 1.8, 6.0); else if (h > 0.80 && f.y < 1.0 && f.x < 11.0) lv -= 0.8;
	}
	NORMAL = normalize((VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz); ROUGHNESS = 1.0;
	EMISSION = pack(0.0, 0.0, floor(m.r * 255.0 + 0.5), lv - down, floor(m.b * 2.0 + 0.5) * 4.0); ALBEDO = vec3(0.0, 0.0, open_);
}
