shader_type spatial;
render_mode unshaded, cull_disabled, depth_test_disabled, depth_draw_never, fog_disabled, shadows_disabled;
#include "common.gdshaderinc"
// The last pass of a mockup: sky, lines, grading. Nothing here that a game could not do every frame.
uniform sampler2D scr : hint_screen_texture, filter_nearest, repeat_disable; uniform sampler2D dep : hint_depth_texture, filter_nearest, repeat_disable; uniform sampler2D nrm : hint_normal_roughness_texture, filter_nearest, repeat_disable;
uniform vec3 sky_top = vec3(0.02); uniform vec3 sky_low = vec3(0.1); uniform vec3 ink = vec3(0.02); uniform vec4 moon = vec4(0.0);      // x y (0..1) radius in heights
uniform vec3 moon_col = vec3(1.0); uniform float vig = 0.4; uniform float layers = 0.0; uniform float day = 0.0; uniform float horizon = 0.25; uniform float gain = 1.0; uniform float lay0 = 20.0; uniform float plan = 0.0;
void vertex() { POSITION = vec4(VERTEX.xy * 2.0, 1.0, 1.0); }
float bayer(ivec2 p) { int x = p.x & 3, y = p.y & 3; int b = ((x ^ y) & 1) * 8 + (y & 1) * 4 + (((x ^ y) >> 1) & 1) * 2 + ((y >> 1) & 1); return (float(b) + 0.5) / 16.0; }
float vz(ivec2 p, vec2 vs, mat4 ip) { float d = texelFetch(dep, clamp(p, ivec2(0), ivec2(vs) - 1), 0).r; if (d < 1e-6) return 900.0; vec4 v = ip * vec4((vec2(p) + 0.5) / vs * 2.0 - 1.0, d, 1.0); return -v.z / v.w; }
vec4 nr(ivec2 p) { vec4 t = texelFetch(nrm, max(p, ivec2(0)), 0); float r = t.a > 0.5 ? 1.0 - t.a : t.a; return vec4(t.rgb * 2.0 - 1.0, r * 255.0 / 127.0); }
void fragment() {
	ivec2 p = ivec2(FRAGCOORD.xy); vec2 vs = VIEWPORT_SIZE, uv = (vec2(p) + 0.5) / vs; vec3 o = texelFetch(scr, p, 0).rgb; float z = vz(p, vs, INV_PROJECTION_MATRIX); vec4 me = nr(p);
	if (z > 800.0) {
		float t = clamp(uv.y / horizon, 0.0, 1.0); vec3 s = mix(lin(sky_top), lin(sky_low), look == 3 ? floor(t * 4.0) / 3.0 : pow(t, 1.4));
		vec2 e = (uv - moon.xy) * vec2(vs.x / vs.y, 1.0); float r = length(e);
		if (look == 2) { float cl = fbm(uv * vec2(5.0, 16.0) + 3.0); s = mix(s, lin(moon_col), smoothstep(0.45, 0.75, cl) * 0.45 * t + 0.35 * exp(-r * 5.0)); }
		if (moon.z > 0.0) { if (r < moon.z) s = lin(moon_col); else if (look == 3) { float a = atan(e.y, e.x) / 6.2832 * 44.0; if (fract(a) < 0.34 && r > moon.z * 1.18 && r < moon.z * (1.6 + 0.8 * hash1(vec2(floor(a), 2.0)))) s = lin(moon_col) * 0.75; else if (abs(r - moon.z * 1.10) < 0.004) s = lin(moon_col); } else s += lin(moon_col) * 0.25 * exp(-(r - moon.z) * 9.0); }
		o = look == 3 ? s : s + o * 0.6;
	} else if (layers > 0.0) { float f = clamp((z - lay0) / layers, 0.0, 1.0); f = look == 3 ? floor(f * 4.0) / 4.0 : f; o = mix(o, lin(sky_low), f * (look == 3 ? 0.9 : 0.75)); }
	o *= gain;
	// lines
	float edge = 0.0, crease = 0.0; bool fig = me.a > 0.875 && z < 800.0; int w = look == 3 ? (plan > 0.5 ? 1 : 2) : 1; bool nfig = false; float nz = z;
	for (int i = 0; i < 4 * (fig ? 1 : w); i++) { int k = i / 4 + 1; ivec2 q = p + ivec2(((i & 1) * 2 - 1) * k * (1 - ((i >> 1) & 1)), ((i & 1) * 2 - 1) * k * ((i >> 1) & 1)); float zn = vz(q, vs, INV_PROJECTION_MATRIX); vec4 nn = nr(q); bool nf = nn.a > 0.875 && zn < 800.0;
		if (zn < z - (nf || fig ? (look == 3 && nf && fig ? 0.30 : 0.12) : 0.30 + z * 0.012)) { edge = 1.0; if (nf) nfig = true; nz = min(nz, zn); } if (k == 1 && dot(nn.xyz, me.xyz) < 0.55 && zn < z + 0.3) crease = 1.0; }
	if (look == 1) { if (nfig) o = mix(o, vec3(0.002, 0.002, 0.006), 0.92); else if (edge > 0.0 && z < 60.0) o *= 0.40; }
	else if (look == 2) { if (nfig) o = mix(o, o * o * 0.5 + vec3(0.006, 0.004, 0.010), 0.85); else if (edge > 0.0) o *= 0.72; }
	else { float far = clamp((nz - lay0) / max(layers, 1.0), 0.0, 0.7); vec3 ik = mix(lin(ink), lin(sky_low), far); if (edge > 0.0) o = ik; else if (crease > 0.0 && !fig) o = mix(ik, o, 0.15); }
	// knee, colour of the light and of the dark
	float l = dot(o, vec3(0.3, 0.59, 0.11)); if (look != 3) { o = o / (1.0 + max(l - 0.35, 0.0) * 0.75); }
	vec2 c = uv - vec2(0.5, 0.54); if (plan < 0.5) o *= 1.0 - vig * smoothstep(0.18, 0.62, dot(c, c) * 1.6);
	vec3 s = pow(max(o, vec3(0.0)), vec3(1.0 / 2.2));
	if (look == 1) { float q = 26.0; s = floor(s * q + bayer(p) * 0.9) / q; }
	else if (look == 2) { s = mix(s, s * s * (3.0 - 2.0 * s), 0.35); s = floor(s * 56.0 + bayer(p)) / 56.0; }
	else { float g = hash1(vec2(p)) * 0.5 + vn(vec2(p) * 0.21) * 0.5; s *= 0.965 + 0.05 * g; }
	ALBEDO = pow(max(s, vec3(0.0)), vec3(2.2)); 
}
