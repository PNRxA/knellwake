// The world is written as data, not as colour. resolve.gdshader turns it into palette colours.
//   R = class * 64 + ramp % 64      class: 0 ground, 1 warden, 2 boss, 3 foe, 4 other bodies, 10 11 effects, 12 loose parts, 13 things that stand, 14 what lies in the water, 22 stains
//   G = shade level 0..7 + 8 * (ramp / 64): up to 128 ramps. (R holds whole numbers only up to 2048, half floats, so the rest of the ramp goes here.)
//   B = flag + 16 * sub        flag: 2 = shines by itself; ground: 1 = the moon can reach it, + 4 * wetness (0 dry, 1 damp, 2 water)
//                              sub 0..127 tells neighbours of one class apart, so that a line is drawn between them
// YS stretches heights: figures read taller than the camera would show them.
const float PPM = 46.0;     // low-resolution pixels per metre
const float YS = 1.2;
const float SP = 0.64;      // sine / cosine of the camera pitch
const float CP = 0.768375;
// The local warden is drawn a second time this far nearer to the eye, every other pixel; resolve.gdshader fills these to a flat red shape
// wherever somebody stands in front of him (class 1, sub 127).
const float THROUGH = 6.0;
const vec3 SUN = vec3(-0.62, 0.62, 0.42);     // the drawing light: every figure is modelled from the top left
// Whether lamps and the moon fall on the side of a thing that really looks at them. All faces of our meshes run against the clock: the engine takes
// them for backs and turns their NORMAL over before fragment() sees it, so that a wall is lit from behind. On the maps of act 1
// (`OUTWARD` in view/area.rs) `facing` puts that right; the others were painted with it as it was, and stay so.
global uniform bool outward;
vec3 facing(vec3 turned, vec3 n, mat4 view) { return normalize(outward ? mat3(view) * n : turned); }
// What lies in a mirror: the figure as the eye sees it, turned over at its feet and laid onto the floor. (True optics would show the soles of its
// boots; nobody would know themselves.) z = where the figure stands
vec3 mirrored(vec3 w, float z) {
	vec3 eye = vec3(0.0, SP, CP), up = vec3(0.0, CP, -SP); vec3 o = w - vec3(0.0, 0.0, z); float d = dot(o, eye);
	w -= up * (2.0 * dot(o, up)); w += eye * ((0.015 - w.y) / SP);
	w.x += 0.022 * sin(w.z * 7.0 + floor(TIME * 12.0) * 0.21);
	return w + eye * (0.05 + 0.02 * clamp(d + 2.0, 0.0, 4.0));
}
vec3 pack(float cls, float sub, float ramp, float level, float flag) { float r = floor(ramp + 0.5), b = floor(r / 64.0); return vec3(cls * 64.0 + r - b * 64.0, clamp(level, 0.0, 7.0) + b * 8.0, flag + 16.0 * sub); }
float hash1(vec2 p) { return fract(sin(dot(floor(p), vec2(127.1, 311.7))) * 43758.5453); }
