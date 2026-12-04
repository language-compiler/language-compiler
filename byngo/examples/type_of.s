program TypeOf

function no_result() {
    println("This function has no explicit return value.")
}

function main() {
    println(typeof(42))
    println(typeof(3.14))
    println(typeof(true))
    println(typeof("Byngo"))
    println(typeof(no_result()))
}
