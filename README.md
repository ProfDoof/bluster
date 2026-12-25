# Title Pending

## Motivation

Looking around at the rust Bluetooth programming space, I see a lot of work
supporting two specific use cases. 
1. Creating cross-platform Bluetooth 
low energy (LE) centrals
2. Creating Bluetooth centrals and peripherals for Bluetooth Classic and 
Bluetooth LE on Linux. 

However, there is no library that unifies these works into a single
cross-platform Bluetooth library that supports all aspects of Bluetooth classic
and Bluetooth LE.

The goal of this library is to provide a consistent interface for creating
bluetooth peripherals on all platforms. In the future, if another contributor
decides to support bluetooth centrals, we will gladly support that feature.

## Roadmap

Unfortunately, at this time, I am a PhD student. That means that I do not
have a lot of time to work on personal projects. With that in mind, this
roadmap is tentatively looking at 3 years to complete unless another
contributor comes along to help push it through. Here are the steps that 
will need to be completed:

- [ ] Design the high-level public peripheral API
  - [ ] Identify the exact differences between BLE and classic peripherals
  - [ ] Determine the current peripheral APIs in use for other Linux-based libraries
- [ ] Design the low-level internal peripheral API
- [ ] Add Peripheral support for Linux
  - [ ] Have a thorough understanding of the Bluetooth landscape on Linux
- [ ] Add Peripheral support for Windows
- [ ] Add Peripheral support for Mac
- [ ] (Long Term) Add Central support
  - [ ] For Linux
  - [ ] For Mac
  - [ ] For Windows