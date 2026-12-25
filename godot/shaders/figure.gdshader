shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled;
#include "common.gdshaderinc"
// Everything that is modelled: flat colour by material id. UV.x = ramp, UV.y = level offset.
instance uniform float cls = 13.0;
instance uniform float sub = 0.0;
instance uniform float flash = 0.0;     // 1: struck, drawn white for one key drawing
instance uniform float flag = 0.0;
instance uniform float fade = 0.0;      // 0..1 eaten away in 2 px blocks with a burning edge (negative: with a green one); 2 = every other pixel
instance uniform float over = -1.0;     // ramp override (afterimages)
instance uniform float lift = 0.0; instance uniform float through = 0.0;
instance uniform float flip = 0.0;      // a reflection without anybody above it, all of wet glass: 1000 + z of the figure
instance uniform float trim = -1.0;     // wardens: the ramp of what is 'gold' on the things they wear, by rarity
instance uniform float cloak = -1.0;    // wardens: the ramp that replaces the red of the cloth
uniform float ember_ramp = -5.0;
uniform float soul_ramp = -5.0;
uniform float fire_ramp = -5.0;
uniform float flash_ramp = 30.0; uniform float red_ramp = -5.0; uniform float gore_ramp = -5.0; uniform float capeb_ramp = -5.0; uniform float gold_ramp = -5.0; uniform float ice_ramp = -5.0;
varying flat float ramp; varying flat float bias; varying vec3 wn; varying vec2 wpx;
void vertex() {
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; w.y *= YS; if (flip > 0.5) w = mirrored(w, flip - 1000.0);
	VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; wpx = (mat3(VIEW_MATRIX) * w).xy * PPM;
	VERTEX.z += through * THROUGH;
	if (over >= 0.0) VERTEX.z -= 0.7;       // afterimages stay behind the figure
	wn = normalize(mat3(MODEL_MATRIX) * NORMAL); NORMAL = normalize(mat3(VIEW_MATRIX) * wn);
	ramp = UV.x; bias = UV.y;
	if (trim >= 0.0 && abs(ramp - gold_ramp) < 0.5) ramp = trim; else
	if (cloak >= 0.0) { if (abs(ramp - red_ramp) < 0.5) ramp = cloak; else if (abs(ramp - gore_ramp) < 0.5) { ramp = cloak; bias -= 1.6; } else if (abs(ramp - capeb_ramp) < 0.5) { ramp = cloak; bias -= 2.2; } }
}
void fragment() {
	if (through > 0.5) { ivec2 q = ivec2(floor(wpx)); if (((q.x + q.y) & 1) == 0) discard; }
	bool edge = false; float f = abs(fade);
	if (f > 1.5) { ivec2 q = ivec2(floor(wpx)); if (((q.x + q.y) & 1) == 0) discard; }
	else if (f > 0.0) { float h = hash1(wpx / 2.0) * 0.75 + hash1(wpx / 7.0) * 0.25; if (h < f) discard; edge = h < f + 0.13; }
	vec3 n = normalize(wn); bool fig = cls > 0.5 && cls < 9.5;
	float l = (fig ? 2.45 : 2.75) + (fig ? 2.75 : 2.2) * dot(n, normalize(SUN)) + bias + lift + 0.35 * n.y;
	float r = over >= 0.0 ? over : ramp; float fg = flag;
	if (abs(ramp - ember_ramp) < 0.5) { fg = 2.0; l = 2.6 + 1.9 * n.z + bias; } else if (abs(ramp - fire_ramp) < 0.5) { fg = 2.0; l = 1.6 + 1.6 * n.z + 0.8 * bias; }
	if (trim >= 0.0 && abs(ramp - soul_ramp) < 0.5) { fg = 2.0; l = 3.2 + 1.8 * n.z + 0.5 * bias; }
	if (edge) { r = fade < 0.0 ? soul_ramp : ember_ramp; l = 5.0; fg = 2.0; }
	if (flip > 0.5) { if (trim < 0.0 || abs(ramp - trim) > 0.5) r = ice_ramp; l = l > 6.1 ? 5.2 : clamp(l * 0.56, 0.4, 3.0); ivec2 q = ivec2(floor(wpx)); if ((q.y & 3) == 0 && hash1(vec2(floor(wpx.x / 7.0), floor(wpx.y))) > 0.55) discard; }
	if (flash > 0.45) { r = flash_ramp; l = 4.0; fg = 2.0; }
	NORMAL = normalize(NORMAL); ROUGHNESS = 1.0; ALBEDO = pack(cls, sub, r, l, fg);
}
