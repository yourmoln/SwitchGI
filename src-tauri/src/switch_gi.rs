use glob::glob;
use std::path::PathBuf;
use ini::Ini;

#[tauri::command]
pub fn get_genshin() -> PathBuf{
    for disk in ["C","D","E","F","G"]{
        let mut path_pattern: String = disk.to_string();
        path_pattern+=":/Program Files/Genshin Impac*";
        for entry in glob(&path_pattern).expect("Failed to read glob pattern") {
            match entry {
                Ok(path) => {
                    let mut full_path = path;
                    full_path.push("games");
                    full_path.push("Genshin Impact Game");
                    return full_path;
                },
                Err(e) => println!("{:?}", e),
            }
        }
    }
    PathBuf::from("")
}
#[tauri::command]
pub fn read_config(path:&str) -> String{
    let cps:String;
    // let channel:String;
    let mut config_path: PathBuf = PathBuf::from(path);
    config_path.push("config.ini");
    let conf = Ini::load_from_file(config_path).unwrap();
    if let Some(section) = conf.section(Some("general")) {
        match section.get("cps"){
            Some(value) =>  cps = value.to_string(),
            None => cps = String::from("None")
        }
        // match section.get("channel"){
        //     Some(value) =>  channel = value.to_string(),
        //     None => channel = String::from("None")
        // }
        return cps;
    }
    let text: String = "unknow".to_string();
    text
}
#[tauri::command]
pub fn switch_config(path:&str,target:&str) -> String{
    let cps:&str = &target;
    let channel:&str = match cps {
        "mihoyo" => "1",
        "bilibili" => "14",
        _ => "1"
    };
    let mut config_path: PathBuf = PathBuf::from(path);
    config_path.push("config.ini");
    let mut conf = Ini::load_from_file(&config_path).unwrap();
    conf.with_section(Some("general"))
        .set("cps",cps)
        .set("channel",channel);
    conf.write_to_file(config_path).unwrap();
    let mut text: String = "成功切换至".to_string();
    text+=cps;
    text

}
