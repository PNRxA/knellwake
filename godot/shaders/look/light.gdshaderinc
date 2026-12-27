// How a surface takes light, by direction. A: soft steps with a lot of black between; B: smooth, wrapped, coloured shade; C: two tones, the edge between them hatched.
void light() {
	float d = dot(NORMAL, LIGHT); vec2 fc = FRAGCOORD.xy;
	if (look == 1) { float s = clamp(d * 0.85 + 0.15, 0.0, 1.0) * ATTENUATION; DIFFUSE_LIGHT += s * LIGHT_COLOR / PI; 
		vec3 h = normalize(LIGHT + VIEW); float r = clamp(1.0 - ROUGHNESS, 0.0, 1.0); SPECULAR_LIGHT += LIGHT_COLOR * ATTENUATION * pow(max(dot(NORMAL, h), 0.0), 8.0 + 90.0 * r) * r * r * 0.55; }
	else if (look == 2) { float s = clamp(d * 0.62 + 0.38, 0.0, 1.0); s = LIGHT_IS_DIRECTIONAL ? min(s, smoothstep(0.0, 0.25, d + 0.12) * ATTENUATION + 0.0) * 0.9 + s * 0.1 : s * ATTENUATION; DIFFUSE_LIGHT += s * LIGHT_COLOR / PI; }
	else {
		float s = LIGHT_IS_DIRECTIONAL ? step(0.18, d) * step(0.5, ATTENUATION) : ATTENUATION * clamp(d * 0.6 + 0.4, 0.0, 1.0);
		// an engraver's line: slanting strokes, as broad as it is dark
		float line = abs(fract((fc.x + fc.y) / 7.0) - 0.5) * 2.0;
		if (LIGHT_IS_DIRECTIONAL) { float e = d * step(0.5, ATTENUATION); s = e > 0.42 ? 1.0 : (e > 0.10 ? (line > 0.45 ? 1.0 : 0.25) : 0.0); }
		else s = s > 0.42 ? 1.0 : (s > 0.20 ? 0.62 : (s > 0.075 ? (line > 0.5 ? 0.5 : 0.06) : 0.0));
		DIFFUSE_LIGHT += s * LIGHT_COLOR / PI;
	}
}
