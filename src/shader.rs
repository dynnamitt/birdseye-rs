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

// Wind effect for grass movement
float windEffect(vec2 st) {
    // Create wind waves with different frequencies
    float wind1 = sin(st.x * 0.02 + time * 2.0) * 0.5;
    float wind2 = sin(st.x * 0.05 + time * 1.5 + 1.5) * 0.3;
    float wind3 = sin(st.x * 0.08 + time * 3.0 + 3.0) * 0.2;
    
    // Combine wind layers
    return wind1 + wind2 + wind3;
}

// Grass blade pattern
float grassPattern(vec2 st) {
    // Create vertical grass blade strokes
    vec2 grassSt = st;
    grassSt.x *= 0.1; // Make grass blades thin
    
    // Add wind displacement to Y coordinate
    float windDisplacement = windEffect(st) * 0.3;
    grassSt.y += windDisplacement;
    
    // Create grass blade noise
    float grass = fractalNoise(grassSt * vec2(50.0, 20.0));
    
    // Add some random patches of denser grass
    float patches = fractalNoise(st * 0.05) * 0.3;
    
    return grass + patches;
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
    
    // Convert screen coordinates to world coordinates
    vec2 worldPos = st * resolution;
    
    // Generate grass pattern with wind effect
    float grassValue = grassPattern(worldPos);
    
    // Add some subtle flickering for movement
    float flicker = pixelFlicker(gl_FragCoord.xy) * 0.1;
    
    // Combine grass pattern with flicker
    float finalGrass = grassValue + flicker;
    
    // Create yellow grass colors
    float intensity = 0.4 + finalGrass * 0.6;
    intensity = clamp(intensity, 0.2, 1.0);
    
    // Yellow-green grass color palette
    vec3 darkGrass = vec3(0.3, 0.4, 0.1);   // Dark green-yellow
    vec3 lightGrass = vec3(0.9, 0.8, 0.2);  // Bright yellow
    
    // Mix between dark and light grass based on intensity
    vec3 grassColor = mix(darkGrass, lightGrass, intensity);
    
    // Add wind-based color variation
    float windIntensity = abs(windEffect(worldPos)) * 0.3;
    grassColor += vec3(windIntensity * 0.2, windIntensity * 0.3, 0.0);
    
    gl_FragColor = vec4(grassColor, 0.8);
}
"#;