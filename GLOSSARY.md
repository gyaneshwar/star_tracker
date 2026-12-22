# Time Tracker

A single-user, cross-platform floating countdown timer with TODO tracking, check-ins, and calendar reporting.

## Language

**Session**:
The period of work from login (app launch) to **Log off**. Its wall-clock duration is the **Time spent** for that period.
_Avoid_: work period, shift, login session

**Ping**:
The moment the **Countdown** reaches zero, which triggers a **Check-in** prompt.
_Avoid_: alarm, ring, bell, notification

**Countdown**:
A configurable-duration timer (default 60 minutes) that runs in **Stages**, auto-restarts after each **Ping**, and can be **Paused**.
_Avoid_: cycle, pomodoro, timer run

**Stage**:
A color-coded segment of the **Countdown**, each with its own color and percentage of the total duration. All **Stages** sum to 100%.
_Avoid_: phase, band, segment

**Pause**:
A toggle that stops the **Countdown** until resumed.
_Avoid_: stop, halt

**Float**:
A toggle that keeps the timer window above all other windows.
_Avoid_: pin, always-on-top

**TODO**:
A pending work item shown as a checkbox; it can be reordered, time-tracked, and **In progress**. Unchecked **TODOs** carry forward to the next day.
_Avoid_: task, item, ticket

**DONE**:
A **TODO** that has been checked complete. **DONEs** are not carried to the next day.
_Avoid_: completed task, finished item

**In progress**:
A **TODO** state while its tracking timer is running. Multiple **TODOs** may be in progress at once.
_Avoid_: active, current, working on

**Check-in**:
A **STAR format** record triggered by a **Ping** or the menu, saved with date and time.
_Avoid_: note, update, status

**STAR format**:
A `#`-delimited structure: `# Situation # Task # Action # Result # TODO1 # TODO2 # TODO3`. Text without `#` is treated as the **Action**.

**Log off**:
The action that ends a **Session**, showing editable **DONE**/**TODO** lists before saving.
_Avoid_: sign out, close session

**Ideal timeout**:
A configurable auto-dismiss delay (default 5 seconds) applied to certain popups, cancelled while the user is typing.
_Avoid_: auto-hide, dismiss timer

**Time spent**:
The wall-clock duration of a **Session** from login to **Log off**; the basis for daily, monthly, and yearly working-hours totals.
_Avoid_: active time, billable time, tracked time
