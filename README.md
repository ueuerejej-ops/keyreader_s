
This tool listens to raw keyboard events from `/dev/input/event2` and converts them into text in real time.

## How it works

* Listens only to: `/dev/input/event2`
* Press **NumLock** to toggle input capture ON/OFF
* While active:

  * All typed keys are captured and printed
  * **Enter** → adds a new line
  * **Backspace** → removes last character
* Press **Ctrl + Enter** to finish input and return the result

## Requirements

* Linux
* Access to `/dev/input` (root or input group)

## Run

```bash
sudo cargo run
```
