mod macos;

fn main() {
    println!("Hello, world!");
    println!("trusted {}", macos::permission::is_trusted());
    let binnding = macos::apps::running_apps();
    let first_app = binnding.first();

    let Some(app) = first_app else {
        println!("app not found");
        return;
    };

    println!("first app {:?}", app.name);
    println!("windows of first app {:?}", macos::windows::window_of(app));
}
