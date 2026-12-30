use super::props::{
    draw_moai_silhouette, draw_palm_tree, draw_seagull, draw_sky_and_celestial, draw_wild_horse,
};

use super::WIDTH;
use crate::canvas::VectorCanvas;

pub fn draw_background(canvas: &mut VectorCanvas, bg: &str, t: f32) {
    let tag = bg.to_ascii_lowercase();
    let is_night = tag.contains("night");
    let is_dusk = tag.contains("dusk") || tag.contains("sunset");

    let (horse_coat, horse_mane) = if is_night {
        ([52, 42, 38], [28, 22, 20])
    } else if is_dusk {
        ([92, 62, 45], [45, 30, 22])
    } else {
        ([125, 82, 52], [55, 36, 24])
    };

    if tag.contains("moai") || tag.contains("quarry") {
        draw_moai_quarry(canvas, is_night, is_dusk, horse_coat, horse_mane, t);
    } else if tag.contains("beach") {
        draw_beach(canvas, is_night, is_dusk,t);
    } else if tag.contains("road") {
        draw_coastal_road(canvas, is_night, is_dusk, horse_coat, horse_mane, t);
    } else if tag.contains("airplane") || tag.contains("plane") {
        draw_airplane(canvas);
    } else if tag.contains("airport") {
        draw_airport(canvas);
    } else if tag.contains("cia") || tag.contains("office") {
        draw_cia_office(canvas);
    } else if tag.contains("restaurant") || tag.contains("bar") {
        draw_dining_or_bar(canvas, tag.contains("bar"));
    } else if tag == "park" {
        draw_sky_and_celestial(canvas, false, false);
        canvas.fill_rect(0.0, 534.0, WIDTH as f32, 10.0, [70, 150, 65]);
        canvas.fill_rect(0.0, 544.0, WIDTH as f32, 176.0, [95, 185, 85]);
    } else if tag == "night" {
        draw_sky_and_celestial(canvas, true, false);
        canvas.fill_rect(0.0, 534.0, WIDTH as f32, 8.0, [60, 70, 95]);
        canvas.fill_rect(0.0, 542.0, WIDTH as f32, 178.0, [45, 50, 70]);
            } else if tag.contains("train") || tag.contains("tram") || tag.contains("subway") {
        draw_train_cabin(canvas, is_night, is_dusk, t);
    } else if tag.contains("station") {
        draw_train_station(canvas, is_night, is_dusk);
    } else if tag.contains("street") || tag.contains("bridge") || tag.contains("ledge") {
        draw_european_street(canvas, is_night, is_dusk);
    } else if tag.contains("ferris") || tag.contains("amusement") {
        draw_ferris_wheel(canvas, is_night, is_dusk);
    } else if tag.contains("cathedral") || tag.contains("church") {
        draw_cathedral(canvas);

    } else {
        draw_room(canvas, is_night);
    }
}

fn draw_moai_quarry(
    canvas: &mut VectorCanvas,
    is_night: bool,
    is_dusk: bool,
    horse_coat: [u8; 3],
    horse_mane: [u8; 3],
    t: f32,
) {
    draw_sky_and_celestial(canvas, is_night, is_dusk);
    let sea = if is_night { [25, 45, 75] } else { [55, 135, 195] };
    canvas.fill_rect(0.0, 420.0, WIDTH as f32, 120.0, sea);

    let hill = if is_night { [40, 65, 45] } else { [85, 165, 75] };
    let fg = if is_night { [32, 52, 36] } else { [75, 148, 65] };
    canvas.fill_ellipse(420.0, 540.0, 560.0, 140.0, hill, None);
    canvas.fill_rect(0.0, 534.0, WIDTH as f32, 186.0, fg);

    let stone = if is_night { [70, 75, 85] } else { [125, 122, 118] };
    draw_moai_silhouette(canvas, 210.0, 495.0, 0.95, stone);
    draw_moai_silhouette(canvas, 340.0, 485.0, 1.15, stone);
    draw_moai_silhouette(canvas, 960.0, 490.0, 1.05, stone);
    draw_moai_silhouette(canvas, 1100.0, 505.0, 0.85, stone);

    draw_wild_horse(canvas, 135.0, 536.0, 0.88, true, horse_coat, horse_mane, t, 0.0);
    draw_wild_horse(canvas, 1175.0, 540.0, 0.82, false, horse_coat, horse_mane, t, 2.1);
}

fn draw_beach(canvas: &mut VectorCanvas, is_night: bool, is_dusk: bool, t: f32) {
    draw_sky_and_celestial(canvas, is_night, is_dusk);

    // Seagulls gliding across the sky
    draw_seagull(canvas, 380.0, 155.0, 0.95, is_night, t, 0.0);
    draw_seagull(canvas, 510.0, 185.0, 0.75, is_night, t, 1.4);
    draw_seagull(canvas, 790.0, 140.0, 0.85, is_night, t, 2.7);

    let sea = if is_night { [24, 52, 88] } else { [45, 155, 215] };
    let foam = if is_night { [90, 120, 145] } else { [215, 242, 252] };
    let sand = if is_night { [135, 120, 95] } else { [238, 212, 155] };

    canvas.fill_rect(0.0, 410.0, WIDTH as f32, 104.0, sea);
    // Shoreline wave foam strip
    canvas.fill_rect(0.0, 514.0, WIDTH as f32, 10.0, foam);
    canvas.fill_rect(0.0, 524.0, WIDTH as f32, 196.0, sand);

    // Framing palm trees on left & right edges of the beach
    draw_palm_tree(canvas, 85.0, 535.0, 1.05, 1.0, is_night, t);
    draw_palm_tree(canvas, 1195.0, 538.0, 0.98, -1.0, is_night, t);
}

fn draw_coastal_road(
    canvas: &mut VectorCanvas,
    is_night: bool,
    is_dusk: bool,
    horse_coat: [u8; 3],
    horse_mane: [u8; 3],
    t: f32,
) {
    draw_sky_and_celestial(canvas, is_night, is_dusk);
    let sea = if is_night { [25, 45, 75] } else { [55, 135, 195] };
    let grass = if is_night { [35, 58, 40] } else { [85, 168, 75] };
    canvas.fill_rect(0.0, 420.0, WIDTH as f32, 95.0, sea);
    canvas.fill_rect(0.0, 515.0, WIDTH as f32, 45.0, grass);

    draw_wild_horse(canvas, 1080.0, 545.0, 0.95, false, horse_coat, horse_mane, t, 1.0);

    canvas.fill_rect(0.0, 560.0, WIDTH as f32, 160.0, [58, 62, 70]);
    for i in 0..10 {
        canvas.fill_rect(40.0 + i as f32 * 130.0, 635.0, 70.0, 8.0, [235, 200, 75]);
    }
}

fn draw_airplane(canvas: &mut VectorCanvas) {
    canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [225, 230, 238]);
    canvas.fill_rounded_rect(
        40.0,
        25.0,
        1200.0,
        75.0,
        14.0,
        [200, 208, 220],
        255,
        Some(([150, 160, 175], 3.0)),
    );
    for wx in [220.0, 480.0, 800.0, 1060.0] {
        canvas.fill_rounded_rect(
            wx - 42.0,
            165.0,
            84.0,
            125.0,
            38.0,
            [135, 205, 250],
            255,
            Some(([165, 175, 190], 7.0)),
        );
    }
    canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, [65, 80, 115]);
}

fn draw_airport(canvas: &mut VectorCanvas) {
    canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [215, 222, 230]);
    canvas.fill_rect(80.0, 70.0, 1120.0, 340.0, [155, 215, 250]);
    canvas.fill_rect(80.0, 340.0, 1120.0, 70.0, [110, 115, 125]);
    for gx in [360.0, 640.0, 920.0] {
        canvas.draw_line(gx, 70.0, gx, 410.0, 8.0, [75, 82, 95]);
    }
    canvas.fill_rounded_rect(510.0, 20.0, 260.0, 38.0, 6.0, [35, 55, 95], 255, None);
    canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, [175, 182, 190]);
}

fn draw_cia_office(canvas: &mut VectorCanvas) {
    canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [165, 125, 85]);
    canvas.fill_rect(0.0, 360.0, WIDTH as f32, 180.0, [120, 85, 52]);
    canvas.fill_rounded_rect(
        500.0,
        85.0,
        280.0,
        210.0,
        8.0,
        [180, 220, 245],
        255,
        Some(([65, 45, 30], 8.0)),
    );
    for by in 0..8 {
        canvas.draw_line(
            506.0,
            105.0 + by as f32 * 24.0,
            774.0,
            105.0 + by as f32 * 24.0,
            3.0,
            [235, 235, 230],
        );
    }
    canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, [85, 95, 80]);
}

fn draw_dining_or_bar(canvas: &mut VectorCanvas, is_bar: bool) {
    let wall = if is_bar { [75, 48, 42] } else { [225, 195, 160] };
    let floor = if is_bar { [55, 38, 32] } else { [135, 85, 60] };
    canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, wall);
    for lx in [340.0, 640.0, 940.0] {
        canvas.draw_line(lx, 0.0, lx, 95.0, 4.0, [40, 40, 45]);
        canvas.fill_circle(lx, 105.0, 22.0, [255, 215, 110], None);
    }
    canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, floor);
}

fn draw_room(canvas: &mut VectorCanvas, is_night: bool) {
    let wall = if is_night { [135, 130, 125] } else { [238, 226, 200] };
    let window_sky = if is_night { [25, 35, 65] } else { [155, 215, 250] };
    canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, wall);
    canvas.fill_rect(0.0, 534.0, WIDTH as f32, 8.0, [185, 160, 125]);
    canvas.fill_rect(0.0, 542.0, WIDTH as f32, 178.0, [155, 110, 75]);
    canvas.fill_rounded_rect(
        522.0,
        92.0,
        236.0,
        216.0,
        14.0,
        window_sky,
        255,
        Some(([55, 60, 72], 8.0)),
    );
    canvas.draw_line(640.0, 96.0, 640.0, 304.0, 7.0, [255, 255, 255]);
    canvas.draw_line(526.0, 200.0, 754.0, 200.0, 7.0, [255, 255, 255]);
}


fn draw_train_cabin(canvas: &mut VectorCanvas, is_night: bool, is_dusk: bool, t: f32) {
    // Warm wood-paneled Eurail interior
    canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [145, 102, 68]);
    // Large panoramic train windows with scrolling scenery
    for wx in [140.0, 680.0] {
        canvas.fill_rounded_rect(
            wx,
            85.0,
            460.0,
            250.0,
            16.0,
            if is_night { [22, 30, 58] } else if is_dusk { [225, 135, 85] } else { [150, 212, 248] },
            255,
            Some(([55, 40, 30], 8.0)),
        );
        // Scrolling passing trees/poles outside the window
        let scroll = (t * 280.0) % 420.0;
        let tree_x = wx + 430.0 - scroll;
        if tree_x > wx + 20.0 && tree_x < wx + 440.0 {
            canvas.fill_rect(tree_x, 160.0, 12.0, 170.0, [65, 95, 55]);
        }
    }
    canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, [75, 58, 52]);
}

fn draw_train_station(canvas: &mut VectorCanvas, is_night: bool, is_dusk: bool) {
    draw_sky_and_celestial(canvas, is_night, is_dusk);
    // Arched station canopy & platform
    canvas.fill_rect(0.0, 0.0, WIDTH as f32, 75.0, [65, 75, 88]);
    for px in [180.0, 640.0, 1100.0] {
        canvas.fill_rect(px - 12.0, 75.0, 24.0, 465.0, [80, 88, 98]);
    }
    // Station clock
    canvas.fill_circle(640.0, 145.0, 34.0, [248, 248, 242], Some(([40, 45, 55], 5.0)));
    canvas.draw_line(640.0, 145.0, 640.0, 122.0, 3.5, [30, 32, 40]);
    canvas.draw_line(640.0, 145.0, 658.0, 145.0, 3.5, [30, 32, 40]);
    // Concrete platform floor
    canvas.fill_rect(0.0, 534.0, WIDTH as f32, 186.0, [155, 160, 168]);
}

fn draw_european_street(canvas: &mut VectorCanvas, is_night: bool, is_dusk: bool) {
    draw_sky_and_celestial(canvas, is_night, is_dusk);
    // Historic Viennese facade silhouettes
    let facade = if is_night { [52, 56, 72] } else { [215, 198, 172] };
    canvas.fill_rect(60.0, 180.0, 480.0, 360.0, facade);
    canvas.fill_rect(740.0, 150.0, 480.0, 390.0, facade);
    // Streetlamp glow
    for lx in [300.0, 980.0] {
        canvas.fill_rect(lx - 5.0, 260.0, 10.0, 280.0, [40, 44, 52]);
        canvas.fill_circle(lx, 250.0, 18.0, [255, 225, 130], None);
    }
    // Cobblestone street
    canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, [78, 82, 92]);
}


fn draw_ferris_wheel(canvas: &mut VectorCanvas, is_night: bool, is_dusk: bool) {
    draw_sky_and_celestial(canvas, is_night, is_dusk);
    // Giant Prater Ferris wheel rim & spokes behind the characters
    let wheel_col = [55, 62, 78];
    canvas.fill_circle(640.0, 360.0, 250.0, [255, 255, 255], Some((wheel_col, 10.0)));
    // Re-fill inner sky circle so the wheel looks like an open ring
    let sky_fill = if is_night {
        [22, 28, 54]
    } else if is_dusk {
        [225, 130, 85]
    } else {
        [145, 210, 250]
    };
    canvas.fill_circle(640.0, 360.0, 240.0, sky_fill, None);
    for deg in (0..360).step_by(30) {
        let rad = (deg as f32).to_radians();
        canvas.draw_line(
            640.0,
            360.0,
            640.0 + rad.cos() * 245.0,
            360.0 + rad.sin() * 245.0,
            3.5,
            wheel_col,
        );
    }
    // Gondola cabin floor
    canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, [70, 52, 46]);
}

fn draw_cathedral(canvas: &mut VectorCanvas) {
    // Dark stone interior
    canvas.fill_rect(0.0, 0.0, WIDTH as f32, 540.0, [36, 34, 46]);
    // Tall arched stained-glass windows
    for wx in [260.0, 640.0, 1020.0] {
        canvas.fill_rounded_rect(
            wx - 55.0,
            90.0,
            110.0,
            280.0,
            52.0,
            [75, 110, 175],
            255,
            Some(([25, 24, 32], 6.0)),
        );
    }
    // Warm flickering candle glow along the base
    for cx in (180..=1100).step_by(92) {
        canvas.fill_circle(cx as f32, 495.0, 10.0, [255, 200, 95], None);
    }
    canvas.fill_rect(0.0, 540.0, WIDTH as f32, 180.0, [52, 48, 58]);
}
