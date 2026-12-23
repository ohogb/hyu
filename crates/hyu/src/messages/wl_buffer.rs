use crate::{Connection, Result, wl};

// https://wayland.app/protocols/wayland#wl_buffer:event:release
pub fn release(conn: &Connection, this: wl::Id<wl::Buffer>) -> Result<()> {
	conn.send_message(wlm::Message {
		object_id: *this,
		op: 0,
		args: (),
	})
}
