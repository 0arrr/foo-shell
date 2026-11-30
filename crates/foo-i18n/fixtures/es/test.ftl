language-name = Español
-brand = foo
files = { $count ->
    [0] ningún archivo
    [one] un archivo
    [many] { $count } de archivos
   *[other] { $count } archivos
}
hello = ¡Hola, { $name }!
brand-ref = Te damos la bienvenida a { -brand }
