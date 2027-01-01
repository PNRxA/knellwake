shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
#include "warned.gdshaderinc"
// A warning on the floor: a one-pixel rim that stands from the start, a hatch, and a bright front that reaches the rim when the blow falls.
// INSTANCE: shape 0 circle, 1 cone, 2 lane, 3 ring. Quad spans -1..1 in units of `size`.
instance uniform float shape = 0.0; instance uniform float prog = 0.0; instance uniform vec2 size = vec2(2.0, 2.0); instance uniform float arg = 0.6; instance uniform float ramp = 30.0; instance uniform float gone = 0.0; instance uniform float own = 0.0; /* own: ground of ours, not a warning */
uniform float tick = 0.0; uniform float day = 0.0; uniform float deep = 0.0; uniform float ink = 0.0; uniform float calm = 0.0; /* reduced flash: the bright front is half as wide */
varying vec2 q; varying vec2 wpx;
void vertex() { q = vec2(VERTEX.x, VERTEX.z) * 2.0 * size; vec3 w = (MODEL_MATRIX * vec4(VERTEX.x * 2.0 * size.x, 0.0, VERTEX.z * 2.0 * size.y, 1.0)).xyz; w.y *= YS; wpx = (mat3(VIEW_MATRIX) * w).xy * PPM; VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; VERTEX.z += own > 0.5 ? 0.015 : 0.045; /* above every drawing of ours on the floor */ NORMAL = vec3(0.0, SP, CP); }
void fragment() {
	// d = distance inside the rim in metres, u = 0..1 along the way the blow travels
	float d, u; float r = length(q);
	if (shape < 0.5) { d = size.x - 0.04 - r; u = r / size.x; }
	else if (shape < 1.5) { float a = abs(atan(q.x, q.y)); d = min(size.x - 0.04 - r, r * sin(clamp(arg - a, -1.5, 1.5))); u = r / size.x; }
	else if (shape < 2.5) { d = min(size.x - 0.04 - abs(q.x), size.y - 0.04 - abs(q.y)); u = q.y / size.y * 0.5 + 0.5; }
	else { d = min(size.x - 0.04 - r, r - arg); u = (r - arg) / (size.x - arg); }
	if (d < 0.0) discard;
	vec2 p = floor(wpx + 0.01); float l = -1.0; float px = 1.0 / PPM; float zs = 1.0 / SP;
	vec2 g = vec2(dFdx(d), dFdy(d)); float w = length(g) * 1.05;
	bool dark = false; float r_ = ramp;
	if (own > 0.5) { if (d < w * 1.7) l = 4.4; }      // ours: a thin ring in its own colour, by day and by night
	else if (day > 0.5) {      // on gold and straw red alone is lost: black, a pale line, black; the part that has run is a dark crimson net
		if (d < w * 1.05 || (d > w * 2.6 && d < w * 3.7)) dark = true; else if (d <= w * 2.6) l = 6.2;
		else if (u < prog) { if (u > prog - (calm > 0.5 ? 0.07 : 0.13) / max(size.x, size.y)) l = 6.2; else { l = 1.4; r_ = deep; if (mod(p.x + p.y, 2.0) < 1.0) l = mod(p.x + p.y * 2.0, 8.0) < 2.0 ? 3.2 : -1.0; } }
		else if (mod(p.x + p.y * 2.0, 8.0) < 1.0) { l = 1.6; r_ = deep; }
	}
	else if (d < w) l = 4.6; else if (d < w * 3.0 && d > w * 2.0) l = 2.4;
	else if (u < prog) { if (mod(p.x + p.y * 2.0, 6.0) < 2.0) l = 2.6; if (u > prog - (calm > 0.5 ? 0.06 : 0.11) / max(size.x, size.y)) l = mod(p.x + p.y, 2.0) < 1.0 ? 4.4 : 3.2; }
	else if (mod(p.x + p.y * 2.0, 12.0) < 1.0) l = 1.6;
	if (l >= 0.0 && (own > 0.5 || d > w * 3.7) && on_rim(VERTEX, INV_VIEW_MATRIX, FRAGCOORD.xy)) discard;      // the rim of the one lies over the net of the other
	if (dark) { l = 1.0; r_ = ink; }
	if (l < 0.0 || (gone > 0.0 && hash1(p / 2.0) < gone)) discard;
	NORMAL = vec3(0.0, SP, CP); ALBEDO = pack(10.0, own > 0.5 ? 0.0 : 1.0, r_, l, 2.0);
}
