use macroquad::prelude::*;

pub struct NoiseShader {
    material: Material,
}

impl NoiseShader {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let vertex_shader = VERTEX_SHADER;
        let fragment_shader = FRAGMENT_SHADER;

        let material = load_material(
            ShaderSource::Glsl {
                vertex: vertex_shader,
                fragment: fragment_shader,
            },
            MaterialParams {
                uniforms: vec![
                    UniformDesc::new("time", UniformType::Float1),
                    UniformDesc::new("resolution", UniformType::Float2),
                    UniformDesc::new("fov_center", UniformType::Float2),
                    UniformDesc::new("fov_size", UniformType::Float2),
                    UniformDesc::new("noise_intensity", UniformType::Float1),
                ],
                ..Default::default()
            },
        ).map_err(|e| Box::new(e) as Box<dyn std::error::Error>)?;

        Ok(Self { material })
    }

    pub fn render_fov_noise(&self, center_x: f32, center_y: f32, width: f32, height: f32) {
        // Set shader uniforms
        self.material.set_uniform("time", get_time() as f32);
        self.material.set_uniform("resolution", vec2(screen_width(), screen_height()));
        self.material.set_uniform("fov_center", vec2(center_x, center_y));
        self.material.set_uniform("fov_size", vec2(width, height));
        self.material.set_uniform("noise_intensity", 0.3f32);

        gl_use_material(&self.material);
        
        // Draw a rectangle covering the FOV area
        draw_rectangle(
            center_x - width / 2.0,
            center_y - height / 2.0,
            width,
            height,
            WHITE, // Color will be handled by shader
        );
        
        gl_use_default_material();
    }
}

const VERTEX_SHADER: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;

varying vec2 uv;
varying vec2 screen_pos;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1);
    uv = texcoord;
    screen_pos = (gl_Position.xy + 1.0) * 0.5; // Convert to 0-1 range
}
"#;

const FRAGMENT_SHADER: &str = r#"#version 100
precision highp float;

varying vec2 uv;
varying vec2 screen_pos;

uniform float time;
uniform vec2 resolution;
uniform vec2 fov_center;
uniform vec2 fov_size;
uniform float noise_intensity;

// Simple pseudo-random function
float random(vec2 st) {
    return fract(sin(dot(st.xy, vec2(12.9898, 78.233))) * 43758.5453123);
}

// 2D noise function
float noise(vec2 st) {
    vec2 i = floor(st);
    vec2 f = fract(st);

    // Four corners in 2D of a tile
    float a = random(i);
    float b = random(i + vec2(1.0, 0.0));
    float c = random(i + vec2(0.0, 1.0));
    float d = random(i + vec2(1.0, 1.0));

    // Smooth interpolation
    vec2 u = f * f * (3.0 - 2.0 * f);

    return mix(a, b, u.x) +
           (c - a) * u.y * (1.0 - u.x) +
           (d - b) * u.x * u.y;
}

// Fractional Brownian motion — 5 octaves
float fbm(vec2 st) {
    float value = 0.0;
    float amplitude = 0.5;

    for (int i = 0; i < 5; i++) {
        value += amplitude * noise(st);
        st *= 2.0;
        amplitude *= 0.5;
    }

    return value;
}

void main() {
    vec2 st = floor(gl_FragCoord.xy / 8.0) * 8.0 * 0.005;

    float t = time * 0.15;

    // Domain warping — layer 1
    vec2 q = vec2(
        fbm(st + vec2(0.0, 0.0) + t),
        fbm(st + vec2(5.2, 1.3) + t * 0.8)
    );

    // Domain warping — layer 2
    vec2 r = vec2(
        fbm(st + 4.0 * q + vec2(1.7, 9.2) + t * 0.5),
        fbm(st + 4.0 * q + vec2(8.3, 2.8) + t * 0.7)
    );

    // Final warped noise value
    float f = fbm(st + 4.0 * r);

    // Green fog palette — three-stage mix
    vec3 col = mix(vec3(0.05, 0.15, 0.05), vec3(0.1, 0.35, 0.1), clamp(f * f * 4.0, 0.0, 1.0));
    col = mix(col, vec3(0.15, 0.45, 0.12), clamp(length(q), 0.0, 1.0));
    col = mix(col, vec3(0.2, 0.5, 0.15), clamp(length(r.x), 0.0, 1.0));

    gl_FragColor = vec4(col, 0.85);
}
"#;