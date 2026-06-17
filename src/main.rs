use std::{io};
use image::{ImageBuffer, Rgb, imageops::{FilterType::Lanczos3, resize}};
use std::thread;
use std::time::Duration;
use std::f64::consts::PI;

fn get_input() -> String {
    let mut input = String::new();

    match io::stdin().read_line(&mut input) {
        Ok(_) => input.trim().to_string(),
        Err(_) => {
            println!("Ingresa una entrada valida");
            String::new()
        }
    }
}

fn get_image_buffer_and_route() -> (ImageBuffer<Rgb<u8>, Vec<u8>>, String) {

    println!("Por favor ingresa la direccion de la ruta");
    
    let (img, route) = loop {
        let path = get_input();
        match image::open(&path) {
            Ok(img) => break (img, path),
            Err(_) => println!("Error: Por favor ingresa una ruta valida")
        }
    }; 
    
    (img.to_rgb8(), route)
}

fn save_image(img_buffer: &ImageBuffer<Rgb<u8>, Vec<u8>>, path: &str, postfix: &str) {

    let n = path.len();
    let mut l = n - 1;
    
    for (i, c) in path.char_indices().rev(){
        if c == '.' {
            l = i;
            break
        }
    }
    
    let new_path = format!("{}{}{}{}", &path[0..l], "_", postfix, &path[l..n]);
    
    img_buffer.save(new_path).unwrap();
}

fn invert_colors(img_buffer: &mut ImageBuffer<Rgb<u8>, Vec<u8>>) {

    for pixel in img_buffer.pixels_mut() {
        
        pixel[0] = 255 - pixel[0];
        pixel[1] = 255 - pixel[1];
        pixel[2] = 255 - pixel[2];
    }
}

fn convert_bw(img_buffer: &mut ImageBuffer<Rgb<u8>, Vec<u8>>) {

    let (width, height) = img_buffer.dimensions();

    for y in 0..height {
        for x in 0..width {

            let pixel_rgb = img_buffer.get_pixel_mut(x, y);
            let luma_value = (pixel_rgb[0] as f32 * 0.299) + (pixel_rgb[1] as f32 * 0.587) + (pixel_rgb[2] as f32 * 0.114);
            
            let luma_value = luma_value as u8;
            
            *pixel_rgb = Rgb([luma_value, luma_value, luma_value]);
        }
    }
}

fn normalization(img_buffer: &mut ImageBuffer<Rgb<u8>, Vec<u8>>) {

    if img_buffer.is_empty() {
            return;
        }
    
    convert_bw(img_buffer);

    let mut min = 255;
    let mut max = 0;

    for pixel in img_buffer.pixels(){
        if pixel[0] < min {
            min = pixel[0]
        }
        if pixel[0] > max {
            max = pixel[0]
        }
    }
    if min == max {
        return;
    }

    let range_img = max - min;
    let proportion: f32 = 255.00 / range_img as f32;

    for pixel in img_buffer.pixels_mut() {
        let new_pixel = (pixel[0] as f32 - min as f32) * proportion;
        let new_pixel = new_pixel.round() as u8;

        *pixel = Rgb([new_pixel, new_pixel, new_pixel])
    }
}

fn get_resized_buffer(img_buffer: &ImageBuffer<Rgb<u8>, Vec<u8>>) -> ImageBuffer<Rgb<u8>, Vec<u8>> {
    
    let new_width = 180u32;
    let (actual_width, actual_height) = img_buffer.dimensions();
    let proprtion = actual_width as f32 / actual_height as f32;

    let new_height = ((new_width as f32 / proprtion) / 2.0).round() as u32;

    resize(img_buffer, new_width, new_height, Lanczos3)
}

fn convert_ascii(img_buffer: &mut ImageBuffer<Rgb<u8>, Vec<u8>>) {
    
    invert_colors(img_buffer);
    normalization(img_buffer);
    let new_buffer = get_resized_buffer(img_buffer);

    let symbols = ["@", "%", "#", "*", "+", "=", "-", ":", ".", " "];
    let n = symbols.len();

    let (width, height) = new_buffer.dimensions();

    for y in 0..height {
        for x in 0..width{
            let pixel = new_buffer.get_pixel(x, y);
            let i = (pixel[0] as usize * n ) / 256 ;

            let ascii_symbol = symbols[i];
            print!("{}", ascii_symbol);
        }
        
        thread::sleep(Duration::from_secs_f32(0.02));
        println!();
    }
    get_input();
}

fn gaussian_weight(x: i32, sigma: f64) -> f64{
    let sqr_sigma = sigma * sigma;

    let exponent = -( (x * x) as f64 / (2.0 * sqr_sigma));

    let division = 1.0 / (2.0 * PI * sqr_sigma).sqrt();

    division * exponent.exp()
}

fn get_sigma() -> f64 {
    
    println!("Por favor ingresa sigma 0.1 - 30");
    let sigma: f64 = loop {
        match get_input().parse()  {
            Ok(n) => break n,
            Err(_) => println!("Por favor escribe un numero!")
        }
    };
    
    sigma
}


fn horizontal_blur(img_view: &ImageBuffer<Rgb<u8>, Vec<u8>>, img_write: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, sigma: f64) {


    let (width, height) = img_view.dimensions();
    let k: i32 = (3.0 * sigma).ceil() as i32;


    for y in 0..height {
        for x in 0..width {
            let mut sum = [0.0, 0.0, 0.0];
            let mut weight_count = 0.0;
            
            for i in -k..=k {
                let kernel_x = x as i64 + i as i64;
                if kernel_x < 0 || kernel_x >= width as i64 {
                    continue;
                }
                let weight = gaussian_weight(i, sigma);
                let kernel_pixel = img_view.get_pixel(kernel_x as u32, y);

                sum[0] += kernel_pixel[0] as f64 * weight;
                sum[1] += kernel_pixel[1] as f64 * weight;
                sum[2] += kernel_pixel[2] as f64 * weight;

                weight_count += weight;
            }
            
            let new_pixel = img_write.get_pixel_mut(x, y);
            
            for i in 0..3 {
                let new_channel = sum[i] / weight_count;
                new_pixel[i] = new_channel.round() as u8;
            }
        }
    }
}

fn vertical_blur(img_view: &ImageBuffer<Rgb<u8>, Vec<u8>>, img_write: &mut ImageBuffer<Rgb<u8>, Vec<u8>>, sigma: f64){

    let (width, height) = img_view.dimensions();
    let k: i32 = (3.0 * sigma).ceil() as i32;

    for y in 0..height {
        for x in 0..width {

            let mut sum = [0.0, 0.0, 0.0];
            let mut weight_count = 0.0;
            
            for i in -k..k {    
                let kernel_y = y as i64 + i as i64;
                if kernel_y < 0 || kernel_y >= height as i64 {
                    continue;
                }

                let kernel_pixel = img_view.get_pixel(x, kernel_y as u32);
                let weight = gaussian_weight(i, sigma);

                for i in 0..3{
                    sum[i] += kernel_pixel[i] as f64 * weight;
                }
                weight_count += weight;
            }
            
            let pixel = img_write.get_pixel_mut(x, y);

            for i in 0..3 {
                let new_chanel = sum[i] / weight_count;
                pixel[i] = new_chanel.round() as u8;
            }
        }
    }
}

fn gaussian_blur(img_buffer: &mut ImageBuffer<Rgb<u8>, Vec<u8>>){
    let sigma = get_sigma();
    let mut img_clone = img_buffer.clone();

    horizontal_blur(img_buffer, &mut img_clone, sigma);
    vertical_blur(&img_clone, img_buffer, sigma);
    
}

fn main() {

    println!("============================");
    println!("BIENVENIDO A PHOTORS");
    println!("============================");

    let (img_buffer, path) = get_image_buffer_and_route();


    loop {
        println!("===================================");
        println!("POR FAVOR SELECCIONA UNA OPCIÓN");
        println!("===================================");
        println!("1. Invertir los colores");
        println!("2. Convertir a blanco y negro");
        println!("3. Normalizar contraste");
        println!("4. Convertir a ASCII");
        println!("5. Desenfoque Gaussiano");
        println!("6. Desenfoque Horizontal");
        println!("7. Desenfoque Vertical");
        println!("0. Salir");
        
        let option: u32 = loop {
            match get_input().parse()  {
                Ok(n) => break n,
                Err(_) => println!("Por favor escribe un numero!")
            }
        };

        let mut img_clone = img_buffer.clone();

        match option {
            0 => break,
            1 => {
                invert_colors(&mut img_clone);
                save_image(&img_clone, &path, "inverted");
            },
            2 => {
                convert_bw(&mut img_clone);
                save_image(&img_clone, &path, "bw");
            },
            3 => {
                normalization(&mut img_clone);
                save_image(&img_clone, &path, "norm");
            },
            4 => convert_ascii(&mut img_clone),
            5 => {
                gaussian_blur(&mut img_clone);
                save_image(&img_clone, &path, "gblur");
            }
            6 => {
                let sigma = get_sigma();
                horizontal_blur(&img_buffer, &mut img_clone, sigma);
                save_image(&img_clone, &path, "hblur");
            }
            7 => {
                let sigma = get_sigma();
                vertical_blur(&img_buffer, &mut img_clone, sigma);
                save_image(&img_clone, &path, "vblur");
            }
            _ => println!("Opción no encontrada.")
        }   
    }

    
    println!("Hasta luego!");
}
