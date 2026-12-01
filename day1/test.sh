#!/usr/bin/env bash

#test pt1
test() {
  T=$(diff <(./target/debug/day1 1 input) <(./target/debug/day1-passing 1 input) | wc -l)
  if [ ! "$T" -eq 0 ]; then
    echo "pt1 Test failed"
    exit
  fi
  T=$(diff <(./target/debug/day1 2 input) <(./target/debug/day1-passing 2 input) | wc -l)
  if [ ! "$T" -eq 0 ]; then
    echo "pt2 Test failed"
    exit
  fi
}
perfCheck() {
  echo "===pt1==="
  hyperfine --shell=none --warmup 600 './target/debug/day1-prev 1 input' './target/debug/day1 1 input'
  echo "---------"
  hyperfine --shell=none --warmup 600 './target/release/day1-prev 1 input' './target/release/day1 1 input'
  printf "\n\n"
  echo "===pt2==="
  hyperfine --shell=none --warmup 600 './target/debug/day1-prev 2 input' './target/debug/day1 2 input'
  echo "---------"
  hyperfine --shell=none --warmup 600 './target/release/day1-prev 2 input' './target/release/day1 2 input'

}
# mv ./target/debug/day1 ./target/debug/day1-prev -f
# mv ./target/release/day1 ./target/release/day1-prev -f
cargo build
cargo build --release

test
perfCheck
