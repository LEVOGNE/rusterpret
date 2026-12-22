pub struct Guard(pub &'static str);

impl Drop for Guard {
    fn drop(&mut self) {
        c::note(self.0);
    }
}
