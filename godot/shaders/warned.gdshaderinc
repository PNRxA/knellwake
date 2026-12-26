// The rims of all warnings that are on (view/fx.rs, `show_rims`): whatever is only an effect leaves them free, so nothing but bodies and things lies over them.
// Two for each: shape, half width, half length, arg | middle x z, sine and cosine of its turn. Needs common.gdshaderinc.
uniform vec4 warns[48];
uniform int warns_n = 0;
// metres inside of the rim, negative outside; the same shapes as in telegraph.gdshader
float warn_in(int i, vec2 f) {
	vec4 a = warns[i * 2], b = warns[i * 2 + 1]; vec2 e = f - b.xy; vec2 q = vec2(e.x * b.w - e.y * b.z, e.x * b.z + e.y * b.w); float r = length(q);
	if (a.x < 0.5) return a.y - 0.04 - r;
	if (a.x < 1.5) return min(a.y - 0.04 - r, r * sin(clamp(a.w - abs(atan(q.x, q.y)), -1.5, 1.5)));
	if (a.x < 2.5) return min(a.y - 0.04 - abs(q.x), a.z - 0.04 - abs(q.y));
	return min(a.y - 0.04 - r, r - a.w);
}
// `v`: the pixel as the eye sees it. The floor under it is where the line of sight ends. True where a rim lies there.
bool on_rim(vec3 v, mat4 iv) {
	if (warns_n == 0) return false;
	vec3 p = (iv * vec4(v, 1.0)).xyz, d = iv[2].xyz; vec2 f = (p - d * (p.y / d.y)).xz; bool on = false;
	for (int i = 0; i < warns_n; i++) { float m = warn_in(i, f); float w = length(vec2(dFdx(m), dFdy(m))) * 1.05; if (m > -w * 0.6 && m < w * 3.7) on = true; }
	return on;
}
// a place on the floor that lies in a warning
bool warned(vec2 f) { bool on = false; for (int i = 0; i < warns_n; i++) if (warn_in(i, f) > 0.0) on = true; return on; }
