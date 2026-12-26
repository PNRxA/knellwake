shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
#include "warned.gdshaderinc"
// Loot beam: a column of light drawn as broken vertical lines, brighter at the foot. Instance: ramp, height m, half width px, life 0..1
instance uniform float ramp = 25.0; instance uniform float height = 2.6; instance uniform float half_w = 7.0; instance uniform float grow = 1.0; instance uniform float seed = 0.0;
uniform float tick = 0.0;
varying vec2 p; varying flat float hpx;
void vertex() { vec3 w = MODEL_MATRIX[3].xyz; w.y *= YS; vec3 v = (VIEW_MATRIX * vec4(w, 1.0)).xyz; vec2 c = floor(v.xy * PPM + 0.5); hpx = height * YS * CP * PPM * grow; p = vec2(VERTEX.x * 2.0 * half_w, (VERTEX.y + 0.5) * hpx); VERTEX = vec3((c + p) / PPM, v.z + p.y / PPM * SP / CP + 0.02); NORMAL = vec3(0.0, 0.0, 1.0); }
void fragment() {
	vec2 q = floor(p); float y = q.y / hpx; float x = abs(q.x + 0.5) / half_w; float col = q.x;
	float st = hash1(vec2(col + seed * 7.0, 3.0)); float top = (1.0 - x * 0.75) * (0.62 + 0.38 * st); if (y > top) discard;
	float run = hash1(vec2(col * 1.7 + seed, floor((q.y - tick * (1.0 + floor(st * 3.0))) / 9.0)));
	float l = 6.6 - x * 3.4 - y * 2.6; if (x > 0.25 && run < 0.30 + y * 0.6) discard; if (x <= 0.25 && run < y * 0.75 - 0.2) discard;
	if (on_rim(VERTEX, INV_VIEW_MATRIX, FRAGCOORD.xy)) discard;
	ALBEDO = pack(10.0, 0.0, ramp, max(l + (run > 0.85 ? 1.0 : 0.0), 1.0), 2.0); NORMAL = vec3(0.0, 0.0, 1.0);
}
