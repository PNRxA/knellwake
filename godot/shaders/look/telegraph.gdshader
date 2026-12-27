shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
instance uniform float shape = 0.0; instance uniform float prog = 0.0; instance uniform vec2 size = vec2(2.0, 2.0); instance uniform float arg = 0.6; instance uniform float ramp = 30.0; instance uniform float gone = 0.0; instance uniform float own = 0.0;
uniform float tick = 0.0; uniform float day = 0.0; uniform float deep = 0.0; uniform float ink = 0.0; uniform float calm = 0.0;
varying vec2 q;
void vertex() { q = vec2(VERTEX.x, VERTEX.z) * 2.0 * size; vec3 w = (MODEL_MATRIX * vec4(VERTEX.x * 2.0 * size.x, 0.0, VERTEX.z * 2.0 * size.y, 1.0)).xyz; w.y = w.y * YS + 0.02; VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; VERTEX.z += 0.05; NORMAL = (VIEW_MATRIX * vec4(0.0, 1.0, 0.0, 0.0)).xyz; }
void fragment() {
	float d, u; float r = length(q);
	if (shape < 0.5) { d = size.x - r; u = r / size.x; }
	else if (shape < 1.5) { float a = abs(atan(q.x, q.y)); d = min(size.x - r, r * sin(clamp(arg - a, -1.5, 1.5))); u = r / size.x; }
	else if (shape < 2.5) { d = min(size.x - abs(q.x), size.y - abs(q.y)); u = q.y / size.y * 0.5 + 0.5; }
	else { d = min(size.x - r, r - arg); u = (r - arg) / (size.x - arg); }
	if (d < 0.0) discard;
	ivec2 p = ivec2(FRAGCOORD.xy); vec3 hot = lin(vec3(1.0, 0.30, 0.16)), deepc = lin(vec3(0.62, 0.05, 0.10)); vec3 c = vec3(-1.0);
	bool chk = ((p.x + p.y) & 1) == 0;
	if (own > 0.5) { if (d < 0.06) c = lin(vec3(0.45, 0.95, 0.65)); }
	else if (look == 3) {      // a printed sign: solid rim, broad strokes that fill up
		if (d < 0.10) c = lin(vec3(0.95, 0.24, 0.13)); else if (d < 0.15) c = vec3(0.004); else { float s = fract((q.x + q.y) * 2.2); if (s < (u < prog ? 0.62 : 0.14)) c = lin(vec3(0.95, 0.24, 0.13)) * (u < prog ? 0.85 : 0.6); }
	}
	else {
		if (d < 0.055) c = hot * 1.7; else if (d < 0.10) c = deepc * 0.5;
		else if (u < prog && u > prog - 0.05) c = hot * 1.3; else if (u < prog && chk) c = deepc * 1.2; else if (u >= prog && ((p.x + p.y * 2) & 7) == 0) c = deepc;
		if (look == 2 && d > 0.10 && u < prog - 0.05) c = mix(deepc, hot, 0.25) * (chk ? 0.9 : 0.55);
		if (look == 2 && d > 0.10 && u < prog - 0.05 && ((p.x & 1) + (p.y & 1)) == 0) discard;
	}
	if (c.r < 0.0 || (gone > 0.0 && hash1(vec2(p) / 2.0) < gone)) discard;
	ALBEDO = c; NORMAL = normalize(NORMAL); ROUGHNESS = 0.86;
}
