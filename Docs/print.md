# Output (`std/Output.MC`)

> **Quick Summary:** Monkey C provides standard output printing through `std/Output.MC` via the `Print` struct (`std/Output::Print`), with methods `intiger`, `floating`, `boolean`, `character`, and `string`. Each method takes a single value of its corresponding type and formats it using libc's `printf` inside an inline assembly block.

Printing is implemented in the standard library module [`std/Output.MC`](../std/Output.MC) rather than built into the compiler. To print values, include `std/Output.MC`, declare an instance of `std/Output::Print`, and call the method for the value's type:

```c
include std/Output.MC;

pub fn main() {
    std/Output::Print printer;
    printer::intiger(4);
    printer::floating(3.5f);
    printer::boolean(true);
    printer::character('Z');
    printer::string("hello");
}
```

## Available Methods

| Method | Parameter | Output |
|---|---|---|
| `intiger(int a)` | `int` | Prints an integer followed by a newline (`%d\n`). |
| `floating(float a)` | `float` | Converts the `float` to `double` and prints it (`%f\n`). |
| `boolean(bool a)` | `bool` | Prints `true` or `false` followed by a newline (`%s\n`). |
| `character(char a)` | `char` | Prints a single character followed by a newline (`%c\n`). |
| `string(str a)` | `str` | Prints a string followed by a newline (`%s\n`). |

## How It Works

Because `Print` methods receive `self` in `rdi`, the first explicit parameter arrives in `rsi`/`esi` (or `xmm0` for `floating`). Inside each method's `asm` block, the argument is forwarded to `printf` with the corresponding format string (`fmt_int`, `fmt_float`, `fmt_bool`, `fmt_char`, `fmt_string`) emitted in `.data`.
