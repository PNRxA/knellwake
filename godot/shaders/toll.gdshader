shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
#include "warned.gdshaderinc"
// The Toll: sound made visible. A front of three lines runs outwards, echoes hang behind it, notches of the bell's rim ride on it.
instance uniform float front = 1.0; instance uniform float size = 6.0; instance uniform float ramp = 31.0; instance uniform float gone = 0.0; instance uniform float peal = 0.0; instance uniform float cool = 0.0;
uniform float tick = 0.0;
varying vec2 q; varying vec2 wpx;
void vertex() { q = VERTEX.xz * 2.0 * size; vec3 w = (MODEL_MATRIX * vec4(VERTEX.x * 2.0 * size, 0.0, VERTEX.z * 2.0 * size, 1.0)).xyz; w.y *= YS; wpx = (mat3(VIEW_MATRIX) * w).xy * PPM; VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; VERTEX.z += 0.035; NORMAL = vec3(0.0, SP, CP); }
void fragment() {
	float r = length(q), a = atan(q.y, q.x) / TAU; float d = front - r; if (d < -0.10 || d > 2.6) discard;
	float w = (0.62 + 0.36 * abs(q.y) / max(r, 0.01)) / PPM; float l = -1.0;
	if (peal > 0.5 && d > 0.0 && d < 1.5 && mod(floor(wpx.x + 0.01) + floor(wpx.y + 0.01) * 2.0, 4.0) < 1.6 - d) l = 3.4 - d;
	if (abs(d) < w * (peal > 0.5 ? 4.2 : 2.2)) l = 6.6; else if (abs(d - 0.11) < w * 1.2) l = 5.0; else if (abs(d - 0.20) < w) l = 3.6;
	for (int i = 1; i < 4; i++) { float e = 0.34 * float(i) + 0.12 * float(i * i); float seg = hash1(vec2(floor(a * 40.0 + float(i) * 3.0), float(i) + floor(tick / 2.0))); if (abs(d - e) < w && seg > 0.18 + 0.22 * float(i)) l = max(l, 4.4 - float(i) * 0.8); }
	float n = peal > 0.5 ? 24.0 : 12.0; float b = abs(fract(a * n) - 0.5) * TAU / n * r;
	if (b < w * 1.5 && d > 0.0 && d < (peal > 0.5 ? 0.75 : 0.42)) l = max(l, 4.6);
	if (peal > 0.5 && abs(d - 0.95) < w * 1.4) l = max(l, 5.6);
	if (l < 0.0 || (gone > 0.0 && hash1(wpx / 2.0) < gone)) discard;
	if (on_rim(VERTEX, INV_VIEW_MATRIX, FRAGCOORD.xy)) discard;
	NORMAL = vec3(0.0, SP, CP); ALBEDO = pack(10.0, 0.0, ramp, min(l, 7.0 - cool * 1.8), 2.0);
}
