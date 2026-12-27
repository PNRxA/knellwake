shader_type spatial;
render_mode cull_disabled, skip_vertex_transform;
#include "common.gdshaderinc"
instance uniform float cls = 1.0; instance uniform float sub = 0.0; instance uniform float flash = 0.0; instance uniform float flag = 1.0; instance uniform float over = -1.0; instance uniform float fade = 0.0;
instance uniform float flip = 0.0; instance uniform float cloak = -1.0; instance uniform float through = 0.0; uniform float r_out; uniform float r_in; uniform float r_trim; uniform float r_white;
varying vec3 wn;
void vertex() {
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; w.y *= YS; VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; if (flip > 0.5 || through > 0.5) VERTEX = vec3(0.0, 0.0, 1e4);
	wn = normalize(mat3(MODEL_MATRIX) * NORMAL); NORMAL = mat3(VIEW_MATRIX) * wn;
}
#include "light.gdshaderinc"
void fragment() {
	vec3 n = normalize(wn); bool inside = !FRONT_FACING; if (inside) n = -n;
	float u = UV.x; float tooth = abs(fract(u * 5.0 + 0.2) - 0.5) * 2.0; float h2 = hash1(vec2(floor(u * 5.0 + 0.2), 4.0));
	if (UV.y > 0.99 - 0.20 * tooth * (0.4 + h2)) discard;
	float l = 3.6 + 1.6 * dot(n, normalize(SUN)); float r = cloak >= 0.0 ? cloak : r_out; if (dot(n, vec3(0.0, SP, CP)) < 0.0) l -= 0.8;
	if (look == 3) l = floor(l * 0.5 + 0.5) * 1.6 + 0.8;
	vec3 c = look == 1 ? pal(r, clamp(l, 0.0, 6.9)) : pals(r, l);
	EMISSION = c * 0.38; ALBEDO = c; ROUGHNESS = 0.95; SPECULAR = 0.1; NORMAL = normalize(FRONT_FACING ? NORMAL : -NORMAL);
}
