use std::ffi::c_int;
use raylib::ffi::{rlBegin, rlColor4ub, rlEnd, rlSetTexture, rlTexCoord2f, rlVertex2f, RL_QUADS};
use raylib::ffi::ShaderUniformDataType::SHADER_UNIFORM_VEC2;
use raylib::ffi::TextureFilter::TEXTURE_FILTER_TRILINEAR;
use raylib::prelude::*;
use raylib::prelude::TextureFilter::TEXTURE_FILTER_BILINEAR;

struct Vec2Pos {
    width: i32,
    height: i32,
}

fn main() {
    println!("Hello, from Initializer!");
    const SCREEN_SIZE: Vec2Pos = Vec2Pos { width: 800, height: 600 };


    let (mut rl, thread) = raylib::init().size(SCREEN_SIZE.width, SCREEN_SIZE.height).title("mochimochinizer").build();
    let background_texture = {
        let path =  "destructed_hope.png";
        let texture = rl.load_texture(&thread,path).expect(format!("Failed to load texture, path:{}",path).as_str());
        texture.set_texture_filter(&thread, TEXTURE_FILTER_BILINEAR);
        texture
    };
    let texture = {
        let path =  "mochi_hoppe.png";
        let texture = rl.load_texture(&thread,path).expect(format!("Failed to load texture, path:{}",path).as_str());
        texture.set_texture_filter(&thread, TEXTURE_FILTER_TRILINEAR);
        texture
    };

    rl.set_target_fps(60);

    //your hoppe positions
    let base_x = 236.0;
    let base_y = 199.0;
    let w = texture.width() as f32;
    let h = texture.height() as f32;

    fn drawl(drawhandler: &mut RaylibDrawHandle, start: &Vector2, end: &Vector2) {
        drawhandler.draw_line(start.x as i32, start.y as i32, end.x as i32, end.y as i32, Color::RED);
    }

    while !rl.window_should_close() {
        let mouse = rl.get_mouse_position();

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::GRAY);
        d.draw_texture(&background_texture, 0,0, Color::WHITE);
        let a = Vector2::new(base_x, base_y);           // 左上
        let mut b = Vector2::new(base_x + w, base_y);       // 右上
        let c = Vector2::new(base_x, base_y + h);       // 左下
        let mut d_pos = Vector2::new(base_x + w, base_y + h); // 右下

        // マウスに近いほど変形を受ける（距離減衰）
        let deform_strength =1.2; // 全体の柔らかさ
        for v in [&mut b, &mut d_pos] {
            if !d.is_cursor_on_screen() {continue;}
            let dx = mouse.x - v.x;
            let dy = mouse.y - v.y;
            let dist = (dx * dx + dy * dy).sqrt();
            let factor = (1.0 / (1.0 + dist * 0.01)) * deform_strength;
            v.x += dx * factor * 0.2;
            v.y += dy * factor * 0.2;
        }
/*
        d.draw_texture_n_patch(
            &texture,
            NPatchInfo{
                source: Rectangle::new(0.0,0.0,texture.width() as f32,texture.height() as f32),
                left: 16,
                top: 0,
                right: 0,
                bottom: 0,
                layout: NPatchLayout::NPATCH_NINE_PATCH,
            },
            Rectangle::new(base_x, base_y, d_pos.x - base_x, d_pos.y - base_y),
            Vector2::zero(),
            0.0,
            Color::WHITE
        );*/

        unsafe {
            use raylib::ffi::*;
            rlSetTexture(texture.id);
            rlBegin(RL_QUADS as c_int);
            rlColor4ub(255, 255, 255, 255);

            // 四隅を自由に定義
            rlTexCoord2f(0.0, 1.0);
            rlVertex2f(a.x,a.y + texture.height as f32); // 左上

            rlTexCoord2f(1.0, 1.0);
            rlVertex2f(b.x,b.y + texture.height as f32); // 右上

            rlTexCoord2f(1.0, 0.0);
            rlVertex2f(d_pos.x,d_pos.y-texture.height as f32); // 右下

            rlTexCoord2f(0.0, 0.0);
            rlVertex2f(c.x,c.y - texture.height as f32); // 左下

            rlEnd();
            rlSetTexture(0);
        }
        d.draw_text(format!("A:{:?}", a).as_str(), 10,10,20,Color::YELLOW);
        d.draw_text(format!("B:{:?}", b).as_str(), 350,10,20,Color::YELLOW);
        d.draw_text(format!("C:{:?}", c).as_str(), 10,30,20,Color::YELLOW);
        d.draw_text(format!("D:{:?}", d_pos).as_str(), 350,30,20,Color::YELLOW);
/*
        drawl(&mut d, &a, &b);
        drawl(&mut d, &b, &d_pos);
        drawl(&mut d, &d_pos, &c);
        drawl(&mut d, &a, &c);*/
        //d.draw_text("Move your mouse", 10,10,20,Color::BLACK);
    }
}
