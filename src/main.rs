mod config;

fn main() -> Result<(), iced_exwlshell::Error> {
    config::interface::interface()
}
