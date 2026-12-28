use copy_to_output::copy_to_output;
use std::{env, io};

fn main() -> io::Result<()> {
	let _ = copy_to_output("bibles", &env::var("PROFILE").unwrap());
	#[cfg(windows)]
	winresource::WindowsResource::new()
		.set_icon("assets/logo.ico")
		.compile()?;
	Ok(())
}