shader_type spatial;
render_mode cull_disabled, skip_vertex_transform;
#include "common.gdshaderinc"
instance uniform float cls = 13.0; instance uniform float sub = 0.0; instance uniform float flash = 0.0; instance uniform float flag = 0.0; instance uniform float fade = 0.0;
instance uniform float over = -1.0; instance uniform float veil = 0.0; uniform vec3 hole = vec3(0.0, 0.0, 1.0); instance uniform float lift = 0.0; instance uniform float through = 0.0;
instance uniform float flip = 0.0; instance uniform float trim = -1.0; instance uniform float hair = -1.0; instance uniform float skin = -1.0; instance uniform float cloak = -1.0;
uniform float hair_mark = -5.0; uniform float skin_mark = -5.0; uniform float ember_ramp = -5.0; uniform float soul_ramp = -5.0; uniform float fire_ramp = -5.0;
uniform float flash_ramp = 30.0; uniform float red_ramp = -5.0; uniform float gore_ramp = -5.0; uniform float capeb_ramp = -5.0; uniform float gold_ramp = -5.0;
instance uniform vec4 tint = vec4(1.0);      // things: another colour for a whole building; a = how far it goes
varying flat float ramp; varying flat float bias; varying vec3 wn; varying vec3 wp;
void vertex() {
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; wp = w; w.y *= YS; VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz;
	if (flip > 0.5 || through > 0.5) VERTEX = vec3(0.0, 0.0, 1e4);
	wn = normalize(mat3(MODEL_MATRIX) * NORMAL); NORMAL = normalize(mat3(VIEW_MATRIX) * wn); ramp = UV.x; bias = UV.y;
	if (hair >= 0.0 && abs(ramp - hair_mark) < 0.5) { ramp = floor(hair); bias += fract(hair) * 8.0 - 4.0; } else if (skin >= 0.0 && abs(ramp - skin_mark) < 0.5) { ramp = floor(skin); bias += fract(skin) * 8.0 - 4.0; } else
	if (trim >= 0.0 && abs(ramp - gold_ramp) < 0.5) ramp = trim; else
	if (cloak >= 0.0) { if (abs(ramp - red_ramp) < 0.5) ramp = cloak; else if (abs(ramp - gore_ramp) < 0.5) { ramp = cloak; bias -= 1.6; } else if (abs(ramp - capeb_ramp) < 0.5) { ramp = cloak; bias -= 2.2; } }
}
#include "light.gdshaderinc"
void fragment() {
	float f = abs(fade); if (f > 0.0 && f < 1.5 && hash1(FRAGCOORD.xy / 2.0) < f) discard;
	vec3 n = normalize(wn); bool fig = cls > 0.5 && cls < 9.5; bool me = cls > 0.5 && cls < 1.5;
	float l = (fig ? 3.5 : 3.3) + (fig ? 1.9 : 1.3) * dot(n, normalize(SUN)) + bias + 0.3 * n.y; float r = over >= 0.0 ? over : ramp; float glow = 0.0;
	if (abs(ramp - ember_ramp) < 0.5 || abs(ramp - fire_ramp) < 0.5 || (trim >= 0.0 && abs(ramp - soul_ramp) < 0.5)) { glow = 1.6; l = 4.2 + 1.2 * n.z + 0.5 * bias; }
	if (flash > 0.45) { r = flash_ramp; l = 5.0; glow = 1.2; }
	if (look == 3) l = floor(l * 0.5 + 0.5) * 1.6 + 0.8;
	vec3 c = look == 1 ? pal(r, clamp(l, 0.0, 6.9)) : pals(r, l);
	if (!fig) c = mix(c, tint.rgb * (0.35 + 1.3 * dot(c, vec3(0.3, 0.59, 0.11))), 1.0 - tint.a);
	// the ones that count are always a little lighter than the place they stand in; a rim from the light behind them
	float rim = pow(1.0 - clamp(dot(normalize(NORMAL), VIEW), 0.0, 1.0), 3.0);
	EMISSION = c * glow + (fig ? c * (me ? 0.30 : (look == 3 ? 0.50 : 0.13)) + (look == 3 ? vec3(0.0) : c * rim * (me ? 1.2 : 0.7)) : vec3(0.0));
	NORMAL = normalize(FRONT_FACING ? NORMAL : -NORMAL); ROUGHNESS = me ? 0.95 : (fig ? 0.9 : 0.8); SPECULAR = 0.1; ALBEDO = c;
}
