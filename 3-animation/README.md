# 3 - Animation

Let's show Santa's progress in real time! Check out [collatz](collatz) for inspiration, then tweak [day1-skeleton](day1-skeleton). Run it using `just dev`.
Challenges, roughly in order of increasing difficulty:

- Control the input, just like Collatz does. See `input_textarea` in [`web/src/lib.rs`](day1-skeleton/web/src/lib.rs).
- Add a progress bar.
- Fix the O(N²) `.max()`-per-frame in [`web/src/plot.rs`](day1-skeleton/web/src/plot.rs).
- Add a CLI.
- Use the Crux [`Time` capability][time] to normalize the animation to steps per millisecond, rather than steps per frame.

[day1-solution](day1-solution) shows the first two.

[time]: https://github.com/redbadger/crux/blob/master/crux_time/README.md
