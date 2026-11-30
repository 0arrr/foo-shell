language-name = English
-brand = foo
-thing = { $case ->
    [upper] THING
   *[lower] thing
}
files = { $count ->
    [0] no files
    [one] one file
   *[other] { $count } files
}
hello = Hello, { $name }!
brand-ref = Welcome to { -brand }
term-args = A { -thing(case: "upper") } and a { -thing }
msg-ref = { hello } Again.
state = { $state ->
    [thinking] Thinking
    [error] Something broke
   *[other] Idle ({ $state })
}
literals = { "quoted A" } and { 42 } and { 1.50 }
number-fn = { NUMBER($n) } items, { NUMBER($n) ->
    [one] singular
   *[other] plural
}
nested = Outer { { "inner" } }
multiline =
    First line
    second line
      indented
only-en = Only in English
missing-var = Hi { $nobody }
empty-select = { $x ->
   *[other] default only
}
