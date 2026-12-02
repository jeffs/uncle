# Collatz CLI

Command line interface to the Collatz application. For example:

```sh
cargo run -q 3
```
```
           3 |**************************************************************************************
          10 |**************************************************************************************
           5 |*******************************************
          16 |**************************************************************************************
           8 |*******************************************
           4 |*********************
           2 |**********
           1 |*****
```

Pro tip: If you have `bat` installed, highlighting the output as C will automatically color numbers that would overflow `i32`.

```sh
cargo run 670617279 $(tput cols)| bat -pl C
```
