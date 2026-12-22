// Acqua, lava e cascate: scorre fra i fotogrammi affiancati dipinti dal motore.
shader_type spatial;
render_mode unshaded, cull_disabled;

uniform sampler2D atlas : source_color, filter_nearest;
uniform float frames = 4.0;
uniform float fps = 5.0;

void fragment() {
	float f = floor(mod(TIME * fps, frames));
	vec4 c = texture(atlas, UV + vec2(f / frames, 0.0));
	if (c.a < 0.5) {
		discard;
	}
	ALBEDO = c.rgb;
}
