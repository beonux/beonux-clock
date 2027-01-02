/* SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors */
/* SPDX-License-Identifier: MIT OR Apache-2.0 */
/* C ABI for beonux-clock, consumed by the native macOS SwiftUI app. */

#ifndef BEONUX_CLOCK_H
#define BEONUX_CLOCK_H

#include <stdbool.h>
#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

typedef struct BeonuxWatch BeonuxWatch;
typedef struct BeonuxTimer BeonuxTimer;

/* Calendar date and clock time broken out for a UTC offset. */
typedef struct {
  int64_t year;
  int64_t month;
  int64_t day;
  uint8_t weekday;
  uint8_t hour;
  uint8_t minute;
  uint8_t second;
} BeonuxLocalTime;

#define BEONUX_PACE_BETWEEN 0
#define BEONUX_PACE_FASTEST 1
#define BEONUX_PACE_SLOWEST 2

BeonuxWatch *beonux_watch_new(void);
void beonux_watch_free(BeonuxWatch *watch);
void beonux_watch_toggle(BeonuxWatch *watch, int64_t now_ms);
void beonux_watch_mark(BeonuxWatch *watch, int64_t now_ms);
void beonux_watch_reset(BeonuxWatch *watch);
int64_t beonux_watch_shown(const BeonuxWatch *watch, int64_t now_ms);
bool beonux_watch_running(const BeonuxWatch *watch);
size_t beonux_watch_round_count(const BeonuxWatch *watch);
int64_t beonux_watch_round_at(const BeonuxWatch *watch, size_t index);
uint8_t beonux_watch_pace_at(const BeonuxWatch *watch, size_t index);

BeonuxTimer *beonux_timer_new(uint32_t id, const uint8_t *name, size_t name_len, int64_t length_ms,
                              int64_t now_ms);
void beonux_timer_free(BeonuxTimer *timer);
int64_t beonux_timer_left(const BeonuxTimer *timer, int64_t now_ms);
bool beonux_timer_is_over(const BeonuxTimer *timer, int64_t now_ms);
bool beonux_timer_running(const BeonuxTimer *timer);
void beonux_timer_toggle(BeonuxTimer *timer, int64_t now_ms);
void beonux_timer_add(BeonuxTimer *timer, int64_t more_ms, int64_t now_ms);

size_t beonux_clock_format_hundredths(int64_t ms, uint8_t *to, size_t room);
size_t beonux_clock_format_minutes(int64_t seconds, uint8_t *to, size_t room);
size_t beonux_clock_city_name(const uint8_t *zone, size_t len, uint8_t *to, size_t room);
BeonuxLocalTime beonux_clock_local_time(int64_t epoch_seconds, int32_t offset_seconds);
int64_t beonux_clock_alarm_next(uint16_t minute, uint8_t days_bits, bool on, int64_t now_seconds,
                                int32_t offset_seconds);

#ifdef __cplusplus
}
#endif

#endif
