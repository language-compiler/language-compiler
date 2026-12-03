program NumericConversions

function main() {
    let whole = 42
    let decimal = to_float(whole)
    println(decimal)

    let positive = to_integer(3.9)
    let negative = to_integer(-3.9)
    println(positive)
    println(negative)

    let result = to_float(10) + 2.5
    println(result)
}
