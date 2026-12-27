shader_type spatial;
render_mode cull_disabled, skip_vertex_transform;
#include "common.gdshaderinc"
// Everything that is built for a mockup. kind: 0 ground, 1 masonry, 2 roof, 3 plain (plaster, wood), 4 lit window, 5 water, 6 flat far land
uniform int kind = 0;
uniform vec3 ca = vec3(0.1); uniform vec3 cb = vec3(0.1); uniform vec3 cc = vec3(0.1); uniform vec3 cd = vec3(0.1);      // sRGB. ground: path, path 2, land, land 2
uniform vec4 seg[40]; uniform float segw[40]; uniform int segs = 0; uniform vec3 disc[12]; uniform int discs = 0;
uniform float wet = 0.0; uniform float glow = 1.0; uniform float day = 0.0;
varying vec3 lp; varying vec3 ln; varying vec3 wp; varying vec3 wn;
void vertex() { lp = VERTEX; ln = NORMAL; vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; wp = w; w.y *= YS; wn = normalize(mat3(MODEL_MATRIX) * NORMAL); VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; NORMAL = mat3(VIEW_MATRIX) * wn; }
#include "light.gdshaderinc"
float path(vec2 p) {      // metres outside of the path, negative on it
	float d = 1e3;
	for (int i = 0; i < segs; i++) { vec2 a = seg[i].xy, b = seg[i].zw - a, q = p - a; float t = clamp(dot(q, b) / max(dot(b, b), 1e-4), 0.0, 1.0); d = min(d, length(q - b * t) - segw[i]); }
	for (int i = 0; i < discs; i++) d = min(d, length(p - disc[i].xy) - disc[i].z);
	return d;
}
// stones: x = 0 in the joint .. 1 on the back of the stone, y = number of the stone
vec2 cobble(vec2 p) {
	p *= vec2(2.3, 3.1); vec2 i = floor(p), f = fract(p); float a = 9.0, b = 9.0; float id = 0.0;
	for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { vec2 g = vec2(float(x), float(y)); vec2 o = vec2(hash1(i + g), hash1(i + g + 31.0)) * 0.55 + 0.22; float d = length((g + o - f)); if (d < a) { b = a; a = d; id = hash1(i + g + 5.0); } else if (d < b) b = d; }
	return vec2(smoothstep(0.0, 0.36, b - a), id);
}
vec2 brick(vec2 p) {
	float row = floor(p.y / 0.34); float w = 0.62 + 0.3 * hash1(vec2(row, 3.0)); p.x += hash1(vec2(row, 1.0)) * 3.0; float col = floor(p.x / w); vec2 f = vec2(fract(p.x / w) * w, fract(p.y / 0.34) * 0.34);
	float d = min(min(f.x, w - f.x), min(f.y, 0.34 - f.y)); return vec2(smoothstep(0.0, 0.055, d), hash1(vec2(col, row + 40.0)));
}
float brush(vec2 p) { vec2 q = p + 0.7 * vec2(fbm(p * 0.6), fbm(p * 0.6 + 9.0)); float n = fbm(q * vec2(0.55, 1.1)); return smoothstep(0.32, 0.68, n); }
void fragment() {
	vec3 n = normalize(wn); vec3 an = abs(normalize(ln)); vec3 c = ca; float rough = 0.82, spec = 0.2, metal = 0.0; vec3 em = vec3(0.0); vec2 bump = vec2(0.0);
	vec3 A = lin(ca), B = lin(cb), C = lin(cc), D = lin(cd);
	if (kind == 0) {
		vec2 p = wp.xz; float rag = (fbm(p * 1.3) - 0.5); float d = path(p) + rag * (look == 3 ? 0.35 : 0.9);
		if (look == 1) {
			float on = smoothstep(0.25, -0.15, d); vec2 k = cobble(p); float keep = step(0.02, on - k.y * 0.75 * step(-0.35, d)); keep = d < -0.35 ? 1.0 : keep;
			float e = 0.03; vec2 g = vec2(cobble(p + vec2(e, 0.0)).x, cobble(p + vec2(0.0, e)).x) - k.x; bump = -g * 0.45 * keep;
			vec3 st = mix(A, B, k.y * 0.5) * (0.78 + 0.22 * k.x); float m = brush(p * 0.7); vec3 ld = mix(C, D, floor(m * 3.0 + 0.5) / 3.0); c = mix(ld, st, keep);
			float pud = smoothstep(0.56, 0.62, fbm(p * 0.42 + 4.0)) * wet * step(d, 0.4); rough = mix(mix(0.78, 0.42, wet), 0.72, 1.0 - keep); 
			if (pud > 0.5) { c = A * 0.35; rough = 0.04; metal = 0.75; bump = vec2(0.0); spec = 0.8; if (day > 0.5) { metal = 0.0; c = A * 0.3; em = vec3(0.17, 0.23, 0.36) * (0.8 + 0.4 * vn(p * vec2(0.8, 3.0))); } }
		} else if (look == 2) {
			float on = smoothstep(0.30, -0.30, d); float m = brush(p * 0.8), f = brush(p * vec2(1.7, 2.6) + 20.0); vec3 pa = mix(A, B, floor(m * 4.0 + 0.5) / 4.0 * 0.8 + 0.2 * f); vec3 la = mix(C, D, m * 0.75 + 0.25 * f);
			vec2 k = cobble(p * 0.62 + 3.0); float slab = step(0.50, k.y) * step(0.35, k.x) * smoothstep(-0.1, -0.7, d) * wet; pa = mix(pa, B * 1.12, slab * 0.40);
			c = mix(la, pa, on); c *= 1.0 - 0.22 * smoothstep(0.35, 0.0, abs(d - 0.12)); rough = 0.8;
		} else {
			c = d < 0.0 ? A : C; if (abs(d) < 0.045) c = vec3(0.006, 0.005, 0.010);
			vec2 g = p / vec2(1.5, 1.3); vec2 i = floor(g); vec2 f = (fract(g) - 0.5 - (vec2(hash1(i + 3.0), hash1(i + 8.0)) - 0.5) * 0.5) * vec2(1.5, 1.3); float h = hash1(i);
			if (d > 0.35 && h > 0.52) { float a = 9.0; for (int j = -1; j <= 1; j++) { float x = f.x - float(j) * 0.10 - float(j) * f.y * -0.35; a = min(a, max(abs(x) - 0.020 * smoothstep(0.14, -0.14, -f.y), abs(f.y) - 0.13 + 0.04 * abs(float(j)))); } if (a < 0.0) c = D; }
			else if (d < -0.35 && h > 0.70) { float a = max(abs(f.y + 0.02 * sin(f.x * 9.0)) - 0.018, abs(f.x) - 0.22); a = min(a, max(abs(f.y - 0.09) - 0.015, abs(f.x - 0.06) - 0.11)); if (a < 0.0) c = B; }
			if (d > 0.09 && d < 0.32 && fract(p.x * 3.3 + p.y * 3.3) < 0.24) c = D;
			rough = 0.8;
		}
	} else if (kind == 1) {
		vec2 u = an.y > 0.7 ? lp.xz : (an.x > an.z ? lp.zy : lp.xy); vec2 k = brick(u);
		if (look == 3) { c = an.y > 0.7 ? B : A; if (k.y > 0.80 && k.x < 0.55 && an.y < 0.7) c = C; }
		else {
			float e = 0.025; vec2 g = vec2(brick(u + vec2(e, 0.0)).x, brick(u + vec2(0.0, e)).x) - k.x; float m = fbm(u * 0.9 + 3.0);
			c = mix(A, B, look == 1 ? floor(k.y * 3.0) / 3.0 : smoothstep(0.3, 0.7, m) * 0.7 + k.y * 0.3) * (look == 1 ? 0.45 + 0.55 * k.x : 0.86 + 0.14 * k.x); bump = an.y > 0.7 ? -g * 0.5 : -g * (look == 1 ? 0.6 : 0.2);
			float moss = smoothstep(0.50, 0.68, fbm(u * vec2(1.3, 0.7) + 11.0) + (an.y > 0.7 ? 0.18 : 0.0)); c = mix(c, C, moss * (look == 1 ? 0.75 : 0.65)); rough = mix(0.8, 0.6, wet);
		}
	} else if (kind == 2) {
		vec2 u = vec2(an.x > an.z ? lp.z : lp.x, length(lp.xy * vec2(an.x > an.z ? 1.0 : 0.0, 1.0)) * 1.15); float row = floor(u.y / 0.30); float col = floor(u.x / 0.34 + 0.5 * mod(row, 2.0)); float f = fract(u.y / 0.30); float h = hash1(vec2(col, row)); float side = abs(fract(u.x / 0.34 + 0.5 * mod(row, 2.0)) - 0.5);
		if (look == 3) { c = A; if (fract(u.y / 0.42) < 0.13) c = C; }
		else if (look == 1) c = mix(A, B, floor(h * 3.0) / 3.0) * (f > 0.82 ? 0.35 : 1.0) * (side > 0.44 ? 0.6 : 1.0); else { float m = brush(u * 0.9); c = mix(A, B, m * 0.65 + h * 0.35) * (f > 0.80 ? 0.70 : 1.0); }
	} else if (kind == 3) {
		vec2 u = an.y > 0.7 ? lp.xz : (an.x > an.z ? lp.zy : lp.xy); float m = brush(u * 0.8 + wp.x * 0.1); c = look == 3 ? A : mix(A, B, look == 1 ? floor(m * 3.0 + 0.5) / 3.0 : m);
	} else if (kind == 4) {
		vec2 u = an.x > an.z ? lp.zy : lp.xy; vec2 g = abs(fract(u / vec2(0.26, 0.34)) - 0.5); c = vec3(0.0); em = A * glow; if (glow < 2.9 && (look != 3 || glow > 1.0 || day > 0.5) && max(g.x, g.y) > 0.43) em = vec3(0.004, 0.003, 0.005);
	} else if (kind == 5) {
		vec2 p = wp.xz; if (look == 3) { c = A; float r0 = floor(p.y / 0.55), s = fract(p.x / 2.6 + hash1(vec2(r0, 2.0))); if (abs(fract(p.y / 0.55) - 0.5 - 0.10 * sin(p.x * 4.0)) < 0.06 && s < 0.45) c = B; }
		else { float m = vn(p * vec2(0.9, 4.0)); c = mix(A, B, smoothstep(0.45, 0.8, m)); rough = 0.03; metal = 0.7; spec = 0.8; bump = vec2(0.0, (vn(p * vec2(1.4, 7.0)) - 0.5) * 0.03); if (glow < 0.5) { rough = 0.75; metal = 0.0; spec = 0.1; } }
	} else { c = mix(A, B, look == 3 ? 0.0 : brush(wp.xz * 0.12)); }
	vec3 nn = n; if (dot(bump, bump) > 0.0) { vec3 t = abs(n.y) > 0.7 ? vec3(1.0, 0.0, 0.0) : normalize(cross(vec3(0.0, 1.0, 0.0), n)); vec3 b = abs(n.y) > 0.7 ? vec3(0.0, 0.0, 1.0) : vec3(0.0, 1.0, 0.0); nn = normalize(n + t * bump.x * 1.5 + b * bump.y * 1.5); }
	ALBEDO = c; EMISSION = em; ROUGHNESS = rough; SPECULAR = spec; METALLIC = metal; NORMAL = normalize(mat3(VIEW_MATRIX) * nn); if (!FRONT_FACING) NORMAL = -NORMAL;
}
