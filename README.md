### Build into micro controller using `probe-rs`

```sh
cargo embed
```

### Debugging with GDB

install `brew install arm-none-eabi-gdb`

run gdb `arm-none-eabi-gdb target/thumbv7em-none-eabihf/debug/rustymicrobit`

connect `(gdb) target remote :1337`

register values `info registers`
