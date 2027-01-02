shader_type spatial;
render_mode unshaded, cull_disabled, skip_vertex_transform, fog_disabled;
#include "common.gdshaderinc"
// Everything that is modelled: flat colour by material id. UV.x = ramp, UV.y = level offset.
instance uniform float cls = 13.0;
instance uniform float sub = 0.0;
instance uniform float flash = 0.0;     // 1: struck, drawn white for one key drawing
instance uniform float flag = 0.0;
instance uniform float fade = 0.0;      // 0..1 eaten away in 2 px blocks with a burning edge (negative: with a green one); 2 = gives way to somebody behind it
instance uniform float over = -1.0;     // ramp override (afterimages)
instance uniform float veil = 0.0; uniform vec3 hole = vec3(0.0, 0.0, 1.0); /* veil 1: half-drawn where it covers the local warden: middle and size of that in world pixels */
instance uniform float lift = 0.0; instance uniform float through = 0.0;
instance uniform float flip = 0.0;      // a reflection without anybody above it, all of wet glass: 1000 + z of the figure
instance uniform float thin = 0.0;      // so much of it is left out, pixel by pixel: what is only a vision hides nobody
instance uniform float trim = -1.0;     // wardens: the ramp of what is 'gold' on the things they wear, by rarity
instance uniform float hair = -1.0; instance uniform float skin = -1.0;      // wardens: ramp, and in the fraction how much lighter or darker (n/8 - 4)
uniform float hair_mark = -5.0; uniform float skin_mark = -5.0;
instance uniform float cloak = -1.0;    // wardens: the ramp that replaces the red of the cloth
uniform float ember_ramp = -5.0;
uniform float soul_ramp = -5.0;
uniform float fire_ramp = -5.0;
uniform float flash_ramp = 30.0; uniform float red_ramp = -5.0; uniform float gore_ramp = -5.0; uniform float capeb_ramp = -5.0; uniform float gold_ramp = -5.0;
varying flat float ramp; varying flat float bias; varying vec3 wn; varying vec2 wpx; varying float high;
void vertex() {
	vec3 w = (MODEL_MATRIX * vec4(VERTEX, 1.0)).xyz; high = w.y; w.y *= YS; if (flip > 0.5) w = mirrored(w, flip - 1000.0);
	VERTEX = (VIEW_MATRIX * vec4(w, 1.0)).xyz; wpx = (mat3(VIEW_MATRIX) * w).xy * PPM;
	VERTEX.z += through * THROUGH;
	if (over >= 0.0) VERTEX.z -= 0.7;       // afterimages stay behind the figure
	wn = normalize(mat3(MODEL_MATRIX) * NORMAL); NORMAL = normalize(mat3(VIEW_MATRIX) * wn);
	ramp = UV.x; bias = UV.y;
	if (hair >= 0.0 && abs(ramp - hair_mark) < 0.5) { ramp = floor(hair); bias += fract(hair) * 8.0 - 4.0; } else if (skin >= 0.0 && abs(ramp - skin_mark) < 0.5) { ramp = floor(skin); bias += fract(skin) * 8.0 - 4.0; } else
	if (trim >= 0.0 && abs(ramp - gold_ramp) < 0.5) ramp = trim; else
	if (cloak >= 0.0) { if (abs(ramp - red_ramp) < 0.5) ramp = cloak; else if (abs(ramp - gore_ramp) < 0.5) { ramp = cloak; bias -= 1.6; } else if (abs(ramp - capeb_ramp) < 0.5) { ramp = cloak; bias -= 2.2; } }
}
void fragment() {
	if (veil > 0.5) { vec2 e = (wpx - hole.xy) / vec2(hole.z, hole.z * 1.35); ivec2 q = ivec2(floor(wpx)); if (dot(e, e) < 1.0 && ((q.x + q.y) & 1) == 0) discard; }
	if (thin > 0.0) { ivec2 q = ivec2(floor(wpx)); int x = q.x & 3, y = q.y & 3; int b = ((x ^ y) & 1) * 8 + (y & 1) * 4 + (((x ^ y) >> 1) & 1) * 2 + ((y >> 1) & 1); if ((float(b) + 0.5) / 16.0 < thin) discard; }
	if (through > 0.5) { ivec2 q = ivec2(floor(wpx)); if (((q.x + q.y) & 1) == 0) discard; }
	bool edge = false; float f = abs(fade); bool ghost = f > 1.5 && high > 0.22;
	// it stands in front of somebody: its foot stays, of the rest one pixel in eight, and `resolve` draws no lines round those
	if (ghost) {      // (1.5 .. 2: on its way there, pixel by pixel)
		ivec2 q = ivec2(floor(wpx)); int x = q.x & 3, y = q.y & 3; int b = ((x ^ y) & 1) * 8 + (y & 1) * 4 + (((x ^ y) >> 1) & 1) * 2 + ((y >> 1) & 1);
		if (((q.x & 3) != ((q.y & 2) == 0 ? 0 : 2) || (q.y & 1) != 0) && (float(b) + 0.5) / 16.0 < (f - 1.5) * 2.0) discard;
	}
	else if (f > 1.5) { }
	else if (f > 0.0) { float h = hash1(wpx / 2.0) * 0.75 + hash1(wpx / 7.0) * 0.25; if (h < f) discard; edge = h < f + 0.13; }
	vec3 n = normalize(wn); bool fig = cls > 0.5 && cls < 9.5;
	float l = (fig ? 2.45 : 2.75) + (fig ? 2.75 : 2.2) * dot(n, normalize(SUN)) + bias + lift + 0.35 * n.y;
	float r = over >= 0.0 ? over : ramp; float fg = flag;
	if (abs(ramp - ember_ramp) < 0.5) { fg = 2.0; l = 2.6 + 1.9 * n.z + bias; } else if (abs(ramp - fire_ramp) < 0.5) { fg = 2.0; l = 1.6 + 1.6 * n.z + 0.8 * bias; }
	if (trim >= 0.0 && abs(ramp - soul_ramp) < 0.5) { fg = 2.0; l = 3.2 + 1.8 * n.z + 0.5 * bias; }
	if (edge) { r = fade < 0.0 ? soul_ramp : ember_ramp; l = 5.0; fg = 2.0; }
	if (flip > 0.5) { fg = 0.0; l = clamp(dot(n, normalize(SUN)) > 0.30 ? 3.9 + 0.4 * bias : 2.3 + 0.4 * bias, 1.0, 5.0); }      // two flat tones, resolve lays the water over them
	if (flash > 0.45) { r = flash_ramp; l = 4.0; fg = 2.0; }
	if (ghost) fg = 4.0;
	NORMAL = facing(NORMAL, n, VIEW_MATRIX); ROUGHNESS = 1.0; ALBEDO = pack(cls, sub, r, l, fg);
}
