use winreg::enums::*;
use winreg::RegKey;

pub fn reg_file_command(reg_key: &str, cmd_path: &str, context_text: &str) { 
    let hkcr = RegKey::predef(HKEY_CLASSES_ROOT);
    let (file_key, _disp) = hkcr.create_subkey(format!("*\\shell\\{}", reg_key)).unwrap();
    let _ = file_key.set_value("", &context_text);
    let _ = file_key.set_value("Icon", &format!("\"{}\"", cmd_path));
    let (file_sub_key, _disp) = file_key.create_subkey("Command").unwrap();
    let _ = file_sub_key.set_value("", &format!("\"{}\" \"%1\"", cmd_path));
}

pub fn reg_dir_command(reg_key: &str, cmd_path: &str, context_text: &str) { 
    let hkcr = RegKey::predef(HKEY_CLASSES_ROOT);
    let (dir_key, _disp) = hkcr.create_subkey(format!("Directory\\shell\\{}", reg_key)).unwrap();
    let _ = dir_key.set_value("", &context_text);
    let _ = dir_key.set_value("Icon", &format!("\"{}\"", cmd_path));
    let (dir_sub_key, _disp) = dir_key.create_subkey("Command").unwrap();
    let _ = dir_sub_key.set_value("", &format!("\"{}\" \"%1\"", context_text));
}

pub fn reg_bg_command(reg_key: &str, cmd_path: &str, context_text: &str) { 
    let hkcr = RegKey::predef(HKEY_CLASSES_ROOT);
    let (bg_key, _disp) = hkcr.create_subkey(format!("Directory\\Background\\shell\\{}", reg_key)).unwrap();
    let _ = bg_key.set_value("", &context_text);
    let _ = bg_key.set_value("Icon", &format!("\"{}\"", cmd_path));
    let (bg_sub_key, _disp) = bg_key.create_subkey("Command").unwrap();
    let _ = bg_sub_key.set_value("", &format!("\"{}\" \"%V\"", context_text));
}