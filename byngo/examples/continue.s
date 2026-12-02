program ContinueTest

function main() {

let x = 0

loop {

    x = x + 1

    if x == 2 {

        continue
    }

    print(x)

    if x == 4 {

        break
    }
}

}
