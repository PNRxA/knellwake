shader_type canvas_item;
// Enlarges the picture by what is not a whole number: every pixel is a square with sharp edges, and only a pixel of the window that lies on such an edge
// is mixed, by how much of it lies on either side. So all are equally large, and nothing trembles when the camera moves.
uniform vec2 glass = vec2(1280.0, 720.0);   // the window
uniform vec2 shift = vec2(0.0);             // the sub-pixel remainder of the camera, in pixels of the window (`Glass` in view/mod.rs)
uniform float k = 1.0;
uniform float edge = 4.0;
void fragment() {
	vec2 t = (UV * glass - shift) / k + edge, seam = floor(t + 0.5);
	COLOR = texture(TEXTURE, (seam + clamp((t - seam) * k, -0.5, 0.5)) * TEXTURE_PIXEL_SIZE);
}
