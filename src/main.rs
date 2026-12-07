use std::env::args;

use interactions::steam::Appids;

mod app;
mod instance;

#[tokio::main]
async fn main() -> Result<(), i8> {
    let args: Vec<String> = args().skip(1).collect();
    // gui code:
    if args.contains(&"--gui".to_string()) {
        app::ModManager::run(iced::Size::new(800.0, 800.0));
    } else if args.contains(&"--install".to_string()) {
        let install_arg_pos = args.iter().position(|item| item == "--install");

        let nxm_link = match args.get(install_arg_pos.unwrap() + 1) {
            Some(v) => v,
            None => {
                println!("No nxm link provided!");
                return Err(-1);
            }
        };
        println!("nxm link found: {nxm_link}");
        return Ok(());
    } else {
        if let Some(v) = interactions::steam::find_game(Appids::SkyrimSE.into()) {
            println!("{v}");
        }

        instance::ensure_data_dir_init();

        return Ok(());
    }
    Ok(())
}
