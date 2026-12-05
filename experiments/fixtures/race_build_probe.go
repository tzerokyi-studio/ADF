package main

import (
    "fmt"
    "sync"
)

func main() {
    var x int
    var wg sync.WaitGroup
    start := make(chan struct{})
    wg.Add(2)
    for i := 0; i < 2; i++ {
        go func() {
            defer wg.Done()
            <-start
            x++
        }()
    }
    close(start)
    wg.Wait()
    fmt.Println(x)
}
