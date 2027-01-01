// The rims of all warnings that are on (view/warned.rs): whatever is only an effect leaves them free, so nothing but bodies and things lies over them.
// Two for each: shape, half width, half length, arg | middle x z, sine and cosine of its turn. A tile of 16 x 16 pixels lists the few that cross it;
// mostly none, and then this is one texel. Call it last, for pixels that would be drawn. Needs common.gdshaderinc.
uniform vec4 warns[48];
uniform int warns_n = 0;
uniform sampler2D warn_tiles : filter_nearest, repeat_disable;
// metres inside of the rim, negative outside; the same shapes as in telegraph.gdshader
float warn_in(int i, vec2 f) {
	vec4 a = warns[i * 2], b = warns[i * 2 + 1]; vec2 e = f - b.xy; vec2 q = vec2(e.x * b.w - e.y * b.z, e.x * b.z + e.y * b.w); float r = length(q);
	if (a.x < 0.5) return a.y - 0.04 - r;
	if (a.x < 1.5) return min(a.y - 0.04 - r, r * sin(clamp(a.w - abs(atan(q.x, q.y)), -1.5, 1.5)));
	if (a.x < 2.5) return min(a.y - 0.04 - abs(q.x), a.z - 0.04 - abs(q.y));
	return min(a.y - 0.04 - r, r - a.w);
}
// `v`: the pixel as the eye sees it, `at`: where it is in the picture. The floor under it is where the line of sight ends. True where a rim lies there.
bool on_rim(vec3 v, mat4 iv, vec2 at) {
	if (warns_n == 0) return false;
	ivec2 t = ivec2(at) / 16; vec2 f = vec2(0.0);
	for (int h = 0; h < 2; h++) {
		ivec4 li = ivec4(texelFetch(warn_tiles, ivec2(t.x * 2 + h, t.y), 0) * 255.0 + 0.5); if (li.x == 255) return false;
		if (h == 0) { vec3 p = (iv * vec4(v, 1.0)).xyz, d = iv[2].xyz; f = (p - d * (p.y / d.y)).xz; }
		for (int j = 0; j < 4; j++) {
			int i = li[j]; if (i == 255) return false;
			float m = warn_in(i, f); if (m < -0.03 || m > 0.15) continue;
			// (one pixel further to the right and one further down: how broad the line is here)
			float w = length(vec2(warn_in(i, f + vec2(1.0 / PPM, 0.0)), warn_in(i, f + vec2(0.0, 1.0 / (PPM * SP)))) - m) * 1.05;
			if (m > -w * 0.6 && m < w * 3.7) return true;
		}
	}
	return false;
}
