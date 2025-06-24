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
precision mediump float;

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

// Fractal noise with time-based animation
float fractalNoise(vec2 st) {
    float value = 0.0;
    float amplitude = 1.0;
    
    // Add multiple octaves of noise with higher contrast
    for (int i = 0; i < 5; i++) {
        value += amplitude * noise(st + time * 0.2 + float(i) * 0.5);
        st *= 2.5;
        amplitude *= 0.4;
    }
    
    return value;
}

// Function to create random pixel changes
float pixelFlicker(vec2 coord) {
    // Create a time-based seed that changes more frequently
    float timeStep = floor(time * 30.0) * 0.033;
    vec2 pixelSeed = coord * 50.0 + timeStep;
    
    // Increase flicker rate to 5% of pixels
    if (random(pixelSeed) > 0.05) {
        return 0.0;
    }
    
    // Generate stronger random intensity changes
    return (random(pixelSeed + 0.7) - 0.5) * 1.2;
}

void main() {
    vec2 st = gl_FragCoord.xy / resolution.xy;
    
    // Convert screen coordinates to world coordinates for noise calculation
    vec2 worldPos = st * resolution;
    
    // Base noise with multiple scales for more complexity
    float noiseValue = fractalNoise(worldPos * 0.005);
    float fineNoise = fractalNoise(worldPos * 0.02) * 0.3;
    
    // Add pixel flickering
    float flicker = pixelFlicker(gl_FragCoord.xy);
    
    // Combine all noise sources
    float finalNoise = noiseValue + fineNoise + flicker;
    
    // Create high-contrast monochrome noise
    float grayValue = 0.5 + finalNoise * 1.5;
    grayValue = clamp(grayValue, 0.0, 1.0);
    
    // Pure monochrome - same value for R, G, B
    vec3 color = vec3(grayValue);
    
    // Higher alpha for more visible effect
    gl_FragColor = vec4(color, 0.7);
}
"#;