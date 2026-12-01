use crux_core::{
    App as CruxApp, Command,
    macros::effect,
    operation::{self, Operation, OperationKind},
    render::{RenderOperation, render},
};

/// We store speed in steps per thousand frames.
const SPEED_DIV: usize = 1000;

/// The maximum computable speed.
const SPEED_DIV_SQ: usize = SPEED_DIV * SPEED_DIV;

/// Cap speed computation input, e.g. slider value.
pub const SPEED_MAX: usize = 2 * SPEED_DIV;

#[derive(Clone, Debug)]
pub enum Event {
    /// Sets the first number of the path.
    Start(u64),
    /// Advances the solver.
    ///
    /// Triggered by resolution of [`RenderFrameOperation`].
    Step,
    /// Sets a speed derived from the value, which should be <= `SPEED_MAX`.
    Speed(usize),
}

/// Requests resolution in an animation frame.
///
/// The term "animation frame" here means a regularly scheduled UI update.
/// Resolving the effect may trigger a subsequent `Step` event, which in turn
/// may emit another `RenderFrameOperation`, and so on until work is complete.
#[derive(Debug)]
pub struct RenderFrameOperation;

impl Operation for RenderFrameOperation {
    type Output = ();
    const KIND: Option<OperationKind> = Some(OperationKind::Request);
}

impl operation::Request for RenderFrameOperation {}

#[effect]
#[derive(Debug)]
pub enum Effect {
    Render(RenderOperation),
    RenderFrame(RenderFrameOperation),
}

struct SpeedModel {
    /// UI control value from which `speed_computed` is calculated.
    slider: usize,
    /// How many steps to process per `SPEED_DIV` animation frames.
    computed: usize,
    /// How many steps had been taken when speed was last set.
    last_len: usize,
    /// How many frames have been rendered since speed was last set.
    frames: usize,
}

impl Default for SpeedModel {
    fn default() -> Self {
        Self {
            slider: SPEED_DIV,
            computed: SPEED_DIV,
            last_len: 0,
            frames: 0,
        }
    }
}

#[derive(Default)]
pub struct Model {
    /// Values traversed on the current Collatz path.
    ///
    /// The first element (if any) is the current starting point.
    path: Vec<u64>,
    speed: SpeedModel,
}

fn checked_mul_add(multiplicand: u64, multiplier: u64, addend: u64) -> Option<u64> {
    multiplicand.checked_mul(multiplier)?.checked_add(addend)
}

/// Implements the [Collatz map](https://oeis.org/A006370), aka the "3x+1" map.
///
/// # Limitations
///
/// Returns `None` if the result would overflow.
fn collatz(value: u64) -> Option<u64> {
    if value.is_multiple_of(2) {
        Some(value / 2)
    } else if let some @ Some(_) = checked_mul_add(value, 3, 1) {
        some
    } else {
        log::error!("overflow on collatz({value})");
        None
    }
}

impl Model {
    /// Returns the value the next step would append to `path`, if any.
    ///
    /// Paths end at 1, or wherever the next value would overflow `u64`.
    fn next(&self) -> Option<u64> {
        self.path
            .last()
            .copied()
            .filter(|&n| n != 1) // “Are we there yet?”
            .and_then(collatz)
    }

    /// Returns true if another step should (and safely can) be taken.
    fn needs_step(&self) -> bool {
        self.next().is_some()
    }

    /// Take a single step on the path.
    fn step(&mut self) {
        self.path.extend(self.next());
    }

    /// Take however many steps `speed` dictates.
    fn advance(&mut self) {
        self.speed.frames += 1;
        // The range goes from how many steps we've taken on this path, to how
        // many steps we want to have taken, after this many frames since the
        // last time speed was set.
        let got = self.path.len() - self.speed.last_len;
        let want = self.speed.frames * self.speed.computed / SPEED_DIV;
        let mut steps = got..want;
        while steps.next().is_some() && self.needs_step() {
            self.step();
        }
    }
}

#[derive(Clone, Default)]
pub struct ViewModel {
    /// Values traversed on the current Collatz path.
    pub path: Vec<u64>,
    /// The value of the speed input control, e.g. slider.
    pub speed: usize,
}

#[derive(Default)]
pub struct App;

/// Renders, and requests another frame if directions remain.
fn animate(model: &Model) -> Command<Effect, Event> {
    if model.needs_step() {
        render().and(Command::request_from_shell(RenderFrameOperation).then_send(|()| Event::Step))
    } else {
        render()
    }
}

fn update_start(start: u64, model: &mut Model) -> Command<Effect, Event> {
    if start == 0 {
        return render();
    }
    let already_animating = model.needs_step();
    model.path = vec![start];
    model.speed.last_len = model.path.len();
    model.speed.frames = 0;
    if already_animating {
        render()
    } else {
        animate(model)
    }
}

/// Computes a speed based on the slider value.
///
/// If we're slowing down (below the default of one step per frame), `slider` is
/// the number of steps to take per `SPEED_DIV` frames. If we're speeding up, we
/// instead apply a simple formula so that moving a slider the same distance to
/// either side of the default value will have a proportionate effect, e.g.
/// halving or doubling.
fn compute_speed(slider: usize) -> usize {
    if slider <= SPEED_DIV {
        return slider;
    }
    SPEED_MAX
        .checked_sub(slider)
        .and_then(|d| SPEED_DIV_SQ.checked_div(d))
        .unwrap_or(SPEED_DIV_SQ)
}

fn update_speed(slider: usize, model: &mut Model) -> Command<Effect, Event> {
    model.speed = SpeedModel {
        slider,
        computed: compute_speed(slider),
        last_len: model.path.len(),
        frames: 0,
    };
    render()
}

impl CruxApp for App {
    type Event = Event;
    type Model = Model;
    type ViewModel = ViewModel;
    type Effect = Effect;

    fn update(&self, event: Event, model: &mut Model) -> Command<Effect, Event> {
        match event {
            Event::Start(s) => update_start(s, model),
            Event::Step => {
                model.advance();
                animate(model)
            }
            Event::Speed(n) => update_speed(n, model),
        }
    }

    fn view(&self, model: &Model) -> ViewModel {
        ViewModel {
            path: model.path.clone(),
            speed: model.speed.slider,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Resolves animation frames. Render is a no-op.
    fn process_effects(effects: impl Iterator<Item = Effect>) {
        for effect in effects {
            match effect {
                Effect::Render(_) => (),
                Effect::RenderFrame(mut request) => {
                    request.resolve(()).expect("resolving animation frame");
                }
            }
        }
    }

    /// Processes the event and resolves requests until no commands remain.
    fn run(event: Event, model: &mut Model) {
        let mut commands = vec![App.update(event, model)];
        while let Some(mut command) = commands.pop() {
            process_effects(command.effects());
            commands.extend(command.events().map(|event| App.update(event, model)));
        }
    }

    #[test]
    fn compute_speed_works() {
        assert_eq!(compute_speed(SPEED_DIV), SPEED_DIV);
        assert_eq!(compute_speed(0), 0);
        assert_eq!(compute_speed(SPEED_MAX), SPEED_DIV * SPEED_DIV);
    }

    #[test]
    fn app_computes_paths() {
        for (start, want) in [
            (0, &[][..]), // Refuse to even start from 0.
            (1, &[1]),
            (2, &[2, 1]),
            (3, &[3, 10, 5, 16, 8, 4, 2, 1]),
            (4, &[4, 2, 1]),
            (5, &[5, 16, 8, 4, 2, 1]),
        ] {
            let mut model = Model::default();
            run(Event::Start(start), &mut model);
            assert_eq!(model.path, want);
        }
    }

    #[test]
    fn first_frame_takes_a_step() {
        let mut model = Model::default();
        drop(App.update(Event::Start(3), &mut model));
        drop(App.update(Event::Step, &mut model));
        assert_eq!(model.path, [3, 10]);
    }

    #[test]
    fn app_stops_before_overflow() {
        let mut model = Model::default();
        run(Event::Start(u64::MAX), &mut model);
        assert_eq!(model.path, [u64::MAX]);

        run(Event::Start(12_327_829_503), &mut model);
        assert_eq!(model.path.last(), Some(&6_907_466_304_801_683_909));
    }

    #[test]
    fn app_stops_at_one_at_any_speed() {
        for slider in [1, SPEED_DIV, SPEED_DIV + SPEED_DIV / 2, SPEED_MAX] {
            let mut model = Model::default();
            run(Event::Speed(slider), &mut model);
            run(Event::Start(4), &mut model);
            assert_eq!(model.path, [4, 2, 1], "slider {slider}");
        }
    }
}
