# beonux-clock · benchmarks

`make bench` runs each step 31 times, 100 rounds each, and prints the middle run for one round. It fails when a step is slower than its limit. In CI, on shared computers, the limits are five times as high.

`make window` does the same for the window, on a screen that nobody sees.

The book has 99 alarms, 99 timers, 99 cities and 999 rounds, the most there is room for.

| Step | Time | Limit |
| :--- | ---: | ---: |
| Day of the calendar and back | 0.01 µs | 1 µs |
| Read the rule of a zone | 0.16 µs | 2 µs |
| What clocks show at a moment | 0.10 µs | 2 µs |
| The next change of the clocks | 3.5 µs | 30 µs |
| Sunrise and sunset | 0.10 µs | 2 µs |
| Understand a typed time | 0.09 µs | 2 µs |
| Understand a typed length | 0.11 µs | 2 µs |
| The next of 99 alarms | 52 µs | 500 µs |
| The pace of 999 rounds | 3.0 µs | 20 µs |
| Read the state file | 74 µs | 1 ms |
| Write the state file | 68 µs | 1 ms |
| Read the list of 418 cities | 79 µs | 1 ms |
| Find a city | 51 µs | 500 µs |
| The state as JSON, with 99 cities | 493 µs | 4 ms |
| What lasts of the JSON | 5.3 µs | 50 µs |

| Window | Time | Limit |
| :--- | ---: | ---: |
| Open the window at World | 51 ms | 500 ms |
| Open the window at Alarms | 81 ms | 500 ms |
| Open the window at Timers | 62 ms | 500 ms |
| Open the window at Stopwatch | 191 ms | 500 ms |
| Go to World | 0.9 ms | 50 ms |
| Go to Alarms | 0.9 ms | 50 ms |
| Go to Timers | 1.9 ms | 50 ms |
| Go to Stopwatch | 1.6 ms | 50 ms |

Measured on a Ryzen AI 9 HX 370 with Linux 7.4 on 30 December 2026, while other work ran on the computer.
