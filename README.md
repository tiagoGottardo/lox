# Lox

My quick implementation of an interpreter for the Lox programming language.

[Take a look at Crafting Interpreters Book](https://craftinginterpreters.com/) (I didn't follow the book, btw).

## Features

- Functions
- Control Flow (If, Else, For, While)
- Variables
- Print statement
- Comments
- Classes (Not implemented yet)

## How to run

```
```sh
# Run repl
cargo run

# Run a file
cargo run -- example/fibonacci.lox
```


# Lox Code Example

```javascript
print "Fibonacci";

fun fibonacci(i) {
  if (i == 1 or i == 0) {
    return i;
  }

  return fibonacci(i - 1) + fibonacci(i - 2);
}

for (var i = 0; i <= 10; i = i + 1) {
  print fibonacci(i);
}
```
