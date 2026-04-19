use godot::prelude::*;
use godot::classes::{Input, INode3D, Node3D, LineEdit, Control};
use godot::global::Key;
use network::NetworkManager;

mod network;

struct HorizonExtension;

#[gdextension]
unsafe impl ExtensionLibrary for HorizonExtension {}

#[derive(GodotClass)]
#[class(base=Node3D)]
struct FreeCam {
    #[export]
    speed: f32,
    #[export]
    sensitivity: f32,

    chat_active: bool,
    network: NetworkManager,
    ui_node: Option<Gd<Control>>, // Кэшируем узел интерфейса тут
    base: Base<Node3D>,
}

#[godot_api]
impl FreeCam {
    #[func]
    fn send_command(&mut self, text: String) {
        godot_print!("Horizon Server: Command -> {}", text);

        if let Some(mut ui) = self.ui_node.as_mut() {
            if let Some(mut edit) = ui.get_node_or_null(&NodePath::from("ChatInput")) {
                edit.queue_free();
            }
        }

        self.network.send_packet(text.as_bytes().to_vec());
        Input::singleton().set_mouse_mode(godot::classes::input::MouseMode::CAPTURED);
        self.chat_active = false;
    }

    fn open_chat(&mut self) {
        let mut edit = LineEdit::new_alloc();
        edit.set_name("ChatInput");

        edit.set_custom_minimum_size(Vector2::new(400.0, 30.0));

        edit.grab_focus();

        Input::singleton().set_mouse_mode(godot::classes::input::MouseMode::VISIBLE);
        self.chat_active = true;
    }

    // ВЫНЕСЛИ ЛОГИКУ ДВИЖЕНИЯ
    fn handle_movement(&mut self, delta: f32) {
        let input = Input::singleton();
        let mut local_dir = Vector3::ZERO;
        let mut current_speed = self.speed;

        if input.is_key_pressed(Key::SHIFT) { current_speed *= 3.0; }

        // Оптимизация проверки нажатых клавиш
        match (input.is_key_pressed(Key::W), input.is_key_pressed(Key::S), input.is_key_pressed(Key::A), input.is_key_pressed(Key::D)) {
            (true, false, false, false) => local_dir.z -= 1.0,
            (false, true, false, false) => local_dir.z += 1.0,
            (false, false, true, false) => local_dir.x -= 1.0,
            (false, false, false, true) => local_dir.x += 1.0,
            _ => {}
        }

        if input.is_key_pressed(Key::SPACE) { local_dir.y += 1.0; }
        if input.is_key_pressed(Key::CTRL) { local_dir.y -= 1.0; }

        if local_dir != Vector3::ZERO {
            let move_vec = local_dir.normalized() * current_speed * delta;
            self.base_mut().translate_object_local(move_vec);
        }
    }
}

#[godot_api]
impl INode3D for FreeCam {
    fn init(base: Base<Node3D>) -> Self {
        Self {
            speed: 10.0,
            sensitivity: 0.1,
            chat_active: false,
            network: NetworkManager::new(),
            ui_node: None,
            base,
        }
    }

    fn ready(&mut self) {
        // КЭШИРУЕМ ПУТЬ ОДИН РАЗ
        let path = NodePath::from("/root/Node3D/Control/MyUI");
        self.ui_node = self.base().get_node_or_null(&path).map(|n| n.cast::<Control>());
    }

    fn process(&mut self, delta: f64) {
        let input = Input::singleton();

        // Работа с кэшированным UI
        if let Some(mut ui) = self.ui_node.clone() {
            if input.is_key_pressed(Key::TAB) && !self.chat_active {
                ui.set_visible(true);
                Input::singleton().set_mouse_mode(godot::classes::input::MouseMode::VISIBLE);
            } else if !self.chat_active {
                ui.set_visible(false);
                Input::singleton().set_mouse_mode(godot::classes::input::MouseMode::CAPTURED);
            }
        }

        if input.is_key_pressed(Key::T) && !self.chat_active {
            self.open_chat();
            return;
        }

        if !self.chat_active {
            self.handle_movement(delta as f32);
        }
    }
}