shader_type spatial;
render_mode cull_disabled, skip_vertex_transform;
#include "common.gdshaderinc"
// Leaves as dabs of a brush (MODEL scale = size, COLOR = colour, INSTANCE_CUSTOM.xyz = the way the crown faces there), or blades of grass (blade = 1).
uniform float blade = 0.0;
varying vec3 col; varying vec2 uv; varying float seed;
void vertex() {
	vec3 o = MODEL_MATRIX[3].xyz; float s = length(MODEL_MATRIX[0].xyz); vec3 w; seed = fract(o.x * 3.17 + o.z * 5.31 + o.y * 7.7); uv = VERTEX.xy;
	if (blade > 0.5) { w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; w.y *= YS; VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; col = COLOR.rgb * (0.55 + 0.6 * UV.y); }
	else { o.y *= YS; float a = seed * 6.28; vec2 q = mat2(vec2(cos(a), sin(a)), vec2(-sin(a), cos(a))) * VERTEX.xy * s; VERTEX = (VIEW_MATRIX * vec4(o, 1.0)).xyz + vec3(q, 0.0); col = COLOR.rgb; }
	NORMAL = mat3(VIEW_MATRIX) * normalize(INSTANCE_CUSTOM.xyz);
}
#include "light.gdshaderinc"
void fragment() {
	float shade_ = 1.0;
	if (blade < 0.5) { float a = atan(uv.y, uv.x), r = length(uv) * 2.0; float l = 0.62 + 0.34 * abs(sin(a * 2.5 + seed * 9.0)); if (r > l) discard; if (look == 1 && r > l - 0.14) shade_ = 0.55; }
	ALBEDO = col * shade_; ROUGHNESS = 0.82; SPECULAR = 0.05; NORMAL = normalize(NORMAL);
	if (look == 2) EMISSION = col * 0.05;
}
