use evdev::{Device, InputEventKind, Key};
use std::fs;
fn key_to_char(key: Key, caps: bool, shift: bool) -> Option<char> {
    let upper = caps ^ shift;

    match key {
        Key::KEY_A => Some(if upper { 'A' } else { 'a' }),
        Key::KEY_B => Some(if upper { 'B' } else { 'b' }),
        Key::KEY_C => Some(if upper { 'C' } else { 'c' }),
        Key::KEY_D => Some(if upper { 'D' } else { 'd' }),
        Key::KEY_E => Some(if upper { 'E' } else { 'e' }),
        Key::KEY_F => Some(if upper { 'F' } else { 'f' }),
        Key::KEY_G => Some(if upper { 'G' } else { 'g' }),
        Key::KEY_H => Some(if upper { 'H' } else { 'h' }),
        Key::KEY_I => Some(if upper { 'I' } else { 'i' }),
        Key::KEY_J => Some(if upper { 'J' } else { 'j' }),
        Key::KEY_K => Some(if upper { 'K' } else { 'k' }),
        Key::KEY_L => Some(if upper { 'L' } else { 'l' }),
        Key::KEY_M => Some(if upper { 'M' } else { 'm' }),
        Key::KEY_N => Some(if upper { 'N' } else { 'n' }),
        Key::KEY_O => Some(if upper { 'O' } else { 'o' }),
        Key::KEY_P => Some(if upper { 'P' } else { 'p' }),
        Key::KEY_Q => Some(if upper { 'Q' } else { 'q' }),
        Key::KEY_R => Some(if upper { 'R' } else { 'r' }),
        Key::KEY_S => Some(if upper { 'S' } else { 's' }),
        Key::KEY_T => Some(if upper { 'T' } else { 't' }),
        Key::KEY_U => Some(if upper { 'U' } else { 'u' }),
        Key::KEY_V => Some(if upper { 'V' } else { 'v' }),
        Key::KEY_W => Some(if upper { 'W' } else { 'w' }),
        Key::KEY_X => Some(if upper { 'X' } else { 'x' }),
        Key::KEY_Y => Some(if upper { 'Y' } else { 'y' }),
        Key::KEY_Z => Some(if upper { 'Z' } else { 'z' }),

        Key::KEY_1 => Some(if shift { '!' } else { '1' }),
        Key::KEY_2 => Some(if shift { '@' } else { '2' }),
        Key::KEY_3 => Some(if shift { '#' } else { '3' }),
        Key::KEY_4 => Some(if shift { '$' } else { '4' }),
        Key::KEY_5 => Some(if shift { '%' } else { '5' }),
        Key::KEY_6 => Some(if shift { '^' } else { '6' }),
        Key::KEY_7 => Some(if shift { '&' } else { '7' }),
        Key::KEY_8 => Some(if shift { '*' } else { '8' }),
        Key::KEY_9 => Some(if shift { '(' } else { '9' }),
        Key::KEY_0 => Some(if shift { ')' } else { '0' }),

        Key::KEY_SPACE => Some(' '),
        Key::KEY_ENTER => Some('\n'),

        Key::KEY_MINUS => Some(if shift { '_' } else { '-' }),
        Key::KEY_EQUAL => Some(if shift { '+' } else { '=' }),
        Key::KEY_LEFTBRACE => Some(if shift { '{' } else { '[' }),
        Key::KEY_RIGHTBRACE => Some(if shift { '}' } else { ']' }),
        Key::KEY_BACKSLASH => Some(if shift { '|' } else { '\\' }),
        Key::KEY_SEMICOLON => Some(if shift { ':' } else { ';' }),
        Key::KEY_APOSTROPHE => Some(if shift { '"' } else { '\'' }),
        Key::KEY_GRAVE => Some(if shift { '~' } else { '`' }),
        Key::KEY_COMMA => Some(if shift { '<' } else { ',' }),
        Key::KEY_DOT => Some(if shift { '>' } else { '.' }),
        Key::KEY_SLASH => Some(if shift { '?' } else { '/' }),
        
        _ => None,
    }
}
use std::io::{self, Write};

fn check_active(key: Key, value: i32, active: &mut bool) {
    if key == Key::KEY_NUMLOCK && value == 1 {
        *active = !*active;
        println!("ACTIVE = {}", *active);
    }
}
fn read_text_antil_enter(device:&mut  Device) ->  Vec<char>{
    let mut caplock = false;
    let mut shift   = false;
    let mut ctrl = false;
    let mut active = false;

let mut char: Vec<char> =  Vec::new();
    println!("Listening on event2...");
    loop {
 
let key = read_ev( device);
check_active(key.0, key.1,&mut active);
    if active{

   if key.0 == Key::KEY_LEFTSHIFT || key.0 == Key::KEY_RIGHTSHIFT{
                    shift = key.1 ==1;
                    continue;
                }
    if key.0 == Key::KEY_CAPSLOCK && key.1 == 1 {
            caplock = !caplock;
            
            continue;
        }

        if key.0 == Key::KEY_LEFTCTRL || key.0 == Key::KEY_RIGHTCTRL {
    ctrl = key.1 == 1;
    continue;
}

 if key.1 == 3 || key.1 == 0 {
                    continue;
                }
              if let Some(ch) = key_to_char(key.0,caplock,shift) {
    print!("{}", ch);
    char.push(ch);
io::stdout().flush().unwrap();

}
if key.0 == Key::KEY_BACKSPACE  && key.1 == 1 || key.1 == 2 && key.0 == Key::KEY_BACKSPACE  {
    char.pop(); 
    print!("\x08 \x08"); 
    std::io::stdout().flush().unwrap();
    continue;
}
if key.0 == Key::KEY_ENTER && ctrl && key.1 == 1 {
       let text: String = char.iter().collect();

    return char;
    continue;

}else if key.0 == Key::KEY_ENTER && key.1==1{
    char.push('\n');
}
    
    
}
}
}

fn main() {
    let event2 = String::from("event2");  
    let mut active = false;
    let mut device = get_device(&event2).expect("Device not found");

    println!("{:?}", device.name());


    let vec = read_text_antil_enter(&mut device);
    println!("{:?}",vec);

}
fn read_ev(device:&mut  Device)->(Key,i32){
    loop{
 for ev in device.fetch_events().unwrap(){
      if let InputEventKind::Key(key) = ev.kind() {
        return (key,ev.value());

      }
      
 }
}

}

fn get_device(name: &str) -> Option<Device> {
    for entry in fs::read_dir("/dev/input").ok()? {
        let path = entry.ok()?.path();
        let path_str = path.to_string_lossy();

        if path_str.contains(name) {
            if let Ok(dev) = Device::open(&path) {
                return Some(dev);
            }
        }
    }
    None
}