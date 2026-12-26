shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
#include "warned.gdshaderinc"
// Crescent in the plane of the quad. Key drawings: `key` 0..5, held on twos by the caller. angle 0 = tail, 1 = head
instance uniform float key = 0.0; instance uniform float ramp = 26.0; instance uniform float sweep = 3.6; instance uniform float thick = 0.42; instance uniform float seed = 0.0; instance uniform float dirn = 1.0; instance uniform float cool = 0.0;
varying vec2 q; varying flat float R;
void vertex() { q = VERTEX.xy * 2.0; R = length(MODEL_MATRIX[0].xyz) * 0.5; vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; w.y *= YS; VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; VERTEX.z += 0.05; NORMAL = vec3(0.0, 0.0, 1.0); }
void fragment() {
	float r = length(q); float a = atan(q.x * dirn, q.y);      // 0 = forward (+y), positive towards the head
	float u = a / sweep + 0.5; if (u < 0.0 || u > 1.0) discard;
	int k = int(key + 0.5);
	float t0 = k == 0 ? 0.0 : (k == 1 ? 0.0 : (k == 2 ? 0.16 : (k == 3 ? 0.42 : 0.62)));
	float t1 = k == 0 ? 0.55 : (k == 1 ? 0.97 : 1.0);
	float fat = k == 0 ? 0.8 : (k == 1 ? 1.15 : (k == 2 ? 0.95 : (k == 3 ? 0.55 : 0.26)));
	float s = (u - t0) / (t1 - t0); if (s < 0.0 || s > 1.0) discard;
	float prof = pow(s, 0.75) * pow(1.0 - s, 0.28) * 1.55;
	float w = thick * fat * prof; float outer = 0.985 - (k > 2 ? 0.0 : 0.02 * sin(s * 9.0 + seed));
	float v = (outer - r) / max(w, 0.001); if (v < 0.0 || v > 1.0) discard;
	// brush striations that follow the arc and tear the tail open
	float lane = floor(v * 7.0); float st = hash1(vec2(lane + seed * 13.0, floor(u * (10.0 + 6.0 * hash1(vec2(lane, 2.0))) + float(k) * 0.35)));
	float tear = (k < 2 ? 0.28 : (k == 2 ? 0.52 : (k == 3 ? 0.75 : 0.9))) * (1.0 - s * 0.85);
	if (st < tear * (0.55 + 0.6 * v)) discard;
	float l = v < 0.10 ? 4.6 : (v < 0.40 ? 6.8 : (v < 0.54 ? 5.4 : (v < 0.70 ? 3.4 : (v < 0.88 ? 2.3 : 1.2))));
	if (st > 0.82 && v > 0.42) l += 1.4; if (k >= 3) l -= 0.8; l = min(l, 7.0 - cool * 3.0); if (s < 0.25) l -= 1.2;
	if (on_rim(VERTEX, INV_VIEW_MATRIX, FRAGCOORD.xy)) discard;
	NORMAL = vec3(0.0, 0.0, 1.0); ALBEDO = pack(11.0, 0.0, ramp, l, 2.0);
}
