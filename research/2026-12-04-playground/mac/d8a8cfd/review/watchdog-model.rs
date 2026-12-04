use std::time::{Duration, Instant};
struct Session { born: Instant, since_use: Duration, since_call: Duration }
impl Session {
    fn waited(&self) -> Duration { self.since_call }
    fn rested(&self) -> Duration { self.since_use }
}
struct Playground { idle: Duration, patience: Duration, life: Duration }
impl Playground {
    fn rest(&self, seat: &Session) -> Duration {
        let asked = seat.waited();
        let call = match asked.is_zero() {
            true => self.idle,
            false => self.patience.saturating_sub(asked),
        };
        self.idle
            .saturating_sub(seat.rested())
            .min(call)
            .min(self.life.saturating_sub(seat.born.elapsed()))
    }

}
fn main() {
    let seconds = Duration::from_secs;
    let keeper = Playground { idle: seconds(10), patience: seconds(2), life: seconds(60) };
    let mut session = Session { born: Instant::now(), since_use: Duration::ZERO, since_call: Duration::ZERO };
    let scheduled = keeper.rest(&session);
    // Model a normal call arriving one second after the keeper scheduled its existing wakeup.
    let arrival = seconds(1);
    let deadline = arrival + keeper.patience;
    session.since_call = Duration::from_millis(1);
    let revised = keeper.rest(&session);
    println!("pending_wake_ms={} arrival_ms={} deadline_ms={} recomputed_interval_ms={}",scheduled.as_millis(),arrival.as_millis(),deadline.as_millis(),revised.as_millis());
    assert!(scheduled <= deadline, "the current wakeup must cover the new deadline or the keeper must be notified");
}
