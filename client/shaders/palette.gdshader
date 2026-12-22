// Ultimo passaggio: ogni pixel dello schermo diventa uno dei 256 colori della
// palette, cercato in una tabella 64x64x64 (8x8 fette da 64x64).
shader_type canvas_item;
render_mode unshaded;

uniform sampler2D screen : hint_screen_texture, filter_nearest, repeat_disable;
uniform sampler2D lut : filter_nearest, repeat_disable;

void fragment() {
	vec3 c = floor(clamp(texture(screen, SCREEN_UV).rgb, 0.0, 1.0) * 63.0 + 0.5);
	vec2 slice = vec2(mod(c.b, 8.0), floor(c.b / 8.0));
	COLOR = vec4(texelFetch(lut, ivec2(slice * 64.0 + c.rg), 0).rgb, 1.0);
}
