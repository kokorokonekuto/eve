## eve
A fetch utility for illumos based operating systems.

### Running eve
After building eve, run `cargo r --release` or `./target/release/eve`. \
Use the help argument to show possible options.

#### Note
I've only tested it on OmniOS, so it might not yet work on other illumos based \
derivatives. eve mostly like won't run correctly on 32-bit versions of illumos \
systems, due to the non-portable wrapper around 64-bit illumos, as those functions \
aren't exposed in the libc crate.
