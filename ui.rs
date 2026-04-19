use godot::prelude::*;
use godot::classes::{TextureRect, Image, ImageTexture};
use godot::classes::image::Format as ImageFormat;
use sciter;

#[derive(GodotClass)]
#[class(base=Node)]
pub struct HorizonUi {
    #[export]
    ui_output_path: NodePath, // Путь к TextureRect в Godot
    
    sciter_engine: Option<sciter::Host>, // Ядро Sciter (инициализируется в ready)
    base: Base<Node>,
}

#[godot_api]
impl INode for HorizonUi {
    fn init(base: Base<Node>) -> Self {
        Self {
            ui_output_path: NodePath::from(""),
            sciter_engine: None, // Host требует HWINDOW, инициализируется в ready()
            base,
        }
    }

    fn ready(&mut self) {
        // 1. Загружаем твой "индустриальный" HTML
        let html_path = std::env::current_dir().unwrap().join("ui/index.html");
        let path_str = format!("file://{}", html_path.to_str().unwrap());
        
        // Загружаем файл в память
        // (Тут нужно будет убедиться, что Sciter подгрузил ресурсы)
        println!("[Horizon UI] Loading interface from: {}", path_str);
    }

    fn process(&mut self, _delta: f64) {
        // Создаем тестовый пустой массив пикселей (1920*1080*4 байта на RGBA)
        let pixels = vec![255u8; 1920 * 1080 * 4]; 

        // 1. Создаем Image правильно (используем правильный Enum)
        let mut image = Image::create_empty(1920, 1080, false, godot::classes::image::Format::RGBA8)
            .expect("Failed to create image");
        
        // 2. Заливаем данные
        image.set_data(1920, 1080, false, godot::classes::image::Format::RGBA8, &PackedByteArray::from_iter(pixels.iter().copied()));

        // 3. Ищем наш TextureRect
        if let Some(texture_rect) = self.base().get_node_or_null(&self.ui_output_path) {
            let mut rect = texture_rect.cast::<TextureRect>();
            
            // 4. Создаем текстуру из картинки (через ссылку &image)
            let tex = ImageTexture::create_from_image(&image)
                .expect("Failed to create texture");
            
            rect.set_texture(&tex);
        }
    }
}