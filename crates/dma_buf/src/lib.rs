#[derive(Debug)]
pub struct Attributes {
	pub width: u32,
	pub height: u32,
	pub format: u32,
	pub modifier: u64,
	pub planes: Vec<Plane>,
}

#[derive(Debug)]
pub struct Plane {
	pub fd: std::os::fd::RawFd,
	pub offset: u32,
	pub stride: u32,
}
