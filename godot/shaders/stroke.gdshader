shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
#include "warned.gdshaderinc"
// Tapered straight or bent stroke from A to B: INSTANCE_CUSTOM = B.xyz offset + width px, COLOR = ramp/255, level/8, bend, group+flag/4 (/32)
varying flat vec4 co; varying vec2 uv; varying flat float len; varying flat float wd;
void vertex() {
	vec3 a = MODEL_MATRIX[3].xyz; vec3 b = a + INSTANCE_CUSTOM.xyz; a.y *= YS; b.y *= YS;
	vec3 va = (VIEW_MATRIX * vec4(a, 1.0)).xyz, vb = (VIEW_MATRIX * vec4(b, 1.0)).xyz;
	vec2 d = vb.xy - va.xy; len = max(length(d), 0.001); vec2 t = d / len, n = vec2(-t.y, t.x);
	uv = UV; wd = INSTANCE_CUSTOM.w; float h = (wd + 2.0 + abs(COLOR.b) * 255.0 * 0.2) / PPM;
	vec3 v = mix(va, vb, UV.x); v.xy += n * (UV.y - 0.5) * 2.0 * h; v.z += 0.02;
	VERTEX = v; co = COLOR; len *= PPM; NORMAL = vec3(0.0, 0.0, 1.0);
}
void fragment() {
	float bend = co.b * 255.0 * 0.2; float h = wd + 2.0 + abs(bend);
	float y = (uv.y - 0.5) * 2.0 * h - bend * (4.0 * uv.x * (1.0 - uv.x) - 0.5);
	float w = max(wd * 0.5 * smoothstep(0.0, 0.55, uv.x) * (1.0 - smoothstep(0.80, 1.0, uv.x) * 0.7), 0.5);
	if (abs(y) > w) discard;
	float g = co.a * 32.0 + 0.01; 
	NORMAL = vec3(0.0, 0.0, 1.0);
	if (on_rim(VERTEX, INV_VIEW_MATRIX, FRAGCOORD.xy)) discard;
	ALBEDO = pack(floor(g), 0.0, co.r * 255.0, co.g * 8.0 - (abs(y) > w - 1.0 && wd > 3.0 ? 1.5 : 0.0) - (1.0 - uv.x) * 1.5, floor(fract(g) * 4.0 + 0.1));
}
