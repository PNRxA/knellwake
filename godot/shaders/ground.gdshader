shader_type spatial;
render_mode ambient_light_disabled, specular_disabled, cull_disabled, fog_disabled;
#include "common.gdshaderinc"
// The painted floor (one texel is one pixel of the screen) and marks on it: a mark draws the same floor again, darker, inside an ellipse.
uniform sampler2D map : filter_nearest, repeat_disable;   // R ramp, G level*32, B wetness
uniform vec4 rect;      // x0 z0 width depth, metres
uniform bool mark = false;
varying vec3 wp; varying vec2 q; varying flat vec4 cu;
void vertex() {
	wp = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; q = VERTEX.xz * 2.0; cu = INSTANCE_CUSTOM;
}
void light() { if (LIGHT_IS_DIRECTIONAL) DIFFUSE_LIGHT += vec3(step(0.5, ATTENUATION)); }
void fragment() {
	float down = 0.0; float open_ = 1.0;
	if (mark) { float r = length(q); if (r > 1.0) discard; down = r < 0.62 ? cu.x : cu.x * 0.55; open_ = 0.0; }
	vec2 uv = (wp.xz - rect.xy) / rect.zw; vec4 m = texelFetch(map, ivec2(floor(uv * vec2(textureSize(map, 0)))), 0);
	NORMAL = normalize((VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz); ROUGHNESS = 1.0;
	EMISSION = pack(0.0, 0.0, floor(m.r * 255.0 + 0.5), m.g * 255.0 / 32.0 - down, floor(m.b * 2.0 + 0.5) * 4.0); ALBEDO = vec3(0.0, 0.0, open_);
}
