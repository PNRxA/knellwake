shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
#include "warned.gdshaderinc"
// Rose window of light on the floor: two rims, twelve lancets with tracery, a small inner rose. One-pixel lines.
instance uniform float draw = 0.0; instance uniform float heat = 0.0; instance uniform float gone = 0.0; instance uniform float thin = 0.0; /* 1: only the rim is left */ uniform float tick = 0.0; uniform float r_a; instance uniform float R = 5.0;
varying vec2 q;
void vertex() { q = VERTEX.xz * 2.4 * R; vec3 w = (MODEL_MATRIX * vec4(q.x, 0.0, q.y, 1.0)).xyz; w.y *= YS; VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; VERTEX.z += 0.03; NORMAL = vec3(0.0, SP, CP); }
float ln(float d, float w) { return step(abs(d), w); }
void fragment() {
	float r = length(q) / R, a = atan(q.y, q.x); float px = 0.60 / PPM / R * (1.0 + 0.55 * abs(q.y) / max(length(q), 0.01)); float prog = abs(fract(a / TAU + 0.25) * 2.0 - 1.0); if (prog > draw * 1.25) discard;
	if (gone > 0.0 && hash1(FRAGCOORD.xy / 2.0) < gone * 1.2) discard;
	float on = 0.0, l = 3.0;
	on = max(on, ln(r - 0.985, px * 1.5)); on = max(on, ln(r - 0.93, px)); on = max(on, ln(r - 0.40, px * 1.2)); on = max(on, ln(r - 0.365, px)); on = max(on, ln(r - 0.12, px));
	if (thin > 0.5) { if (r < 0.90) discard; }
	if (on > 0.5) l = 4.3;
	float n = 12.0; float s = TAU / n; float b = (fract(a / s) - 0.5) * s; vec2 p = vec2(cos(b), sin(b)) * r;
	float hw = p.x < 0.70 ? 0.10 + 0.075 * (p.x - 0.42) / 0.28 : 0.175 * sqrt(clamp((0.905 - p.x) / 0.205, 0.0, 1.0));
	if (p.x > 0.42 && p.x < 0.905) on = max(on, ln(abs(p.y) - hw, px * 1.3)); on = max(on, ln(length(p - vec2(0.72, 0.0)) - 0.075, px)); if (p.x > 0.42 && p.x < 0.645) on = max(on, ln(p.y, px));
	float b2 = (fract(a / s + 0.5) - 0.5) * s; vec2 p2 = vec2(cos(b2), sin(b2)) * r; on = max(on, ln(length(p2 - vec2(0.862, 0.0)) - 0.045, px));
	if (on < 0.5) discard;
	if (on_rim(VERTEX, INV_VIEW_MATRIX, FRAGCOORD.xy)) discard;
	l += heat * 1.2; NORMAL = vec3(0.0, SP, CP); ALBEDO = pack(10.0, 0.0, r_a, min(l, 6.4), 2.0);
}
