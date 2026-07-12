# SoapyRemote Server and Rust Client Implementation Plan

## 1. Objective

Create a SoapyRemote setup that:

1. Runs reliably on Ubuntu 24.04.
2. Initially accepts clients only on the local computer.
3. Later accepts selected computers on the local network.
4. Exposes RTL-SDR, Airspy, and HackRF devices.
5. Uses simple Bash commands to start, stop, inspect, and test the server.
6. Uses Rust programs to configure the SDRs and receive IQ samples.

## 2. Recommended architecture

```text
                        Initial configuration
┌──────────────────────────────────────────────────────────────┐
│ Ubuntu 24.04 computer                                        │
│                                                              │
│  RTL-SDR / Airspy / HackRF                                   │
│              │                                               │
│              ▼                                               │
│  SoapySDR hardware drivers                                   │
│              │                                               │
│              ▼                                               │
│  SoapySDRServer                                              │
│  listening on 127.0.0.1:55132                                │
│              │                                               │
│              ▼                                               │
│  SoapyRemote client plugin                                   │
│              │                                               │
│              ▼                                               │
│  Rust application using the soapysdr crate                   │
└──────────────────────────────────────────────────────────────┘
```

Later, change the server bind address from `127.0.0.1` to the Ubuntu computer's LAN address:

```text
Rust client computer
        │
        │ Ethernet LAN
        ▼
192.168.1.50:55132
SoapySDRServer computer
        │
        ▼
SDR hardware
```

The Rust application does not need to implement the SoapyRemote wire protocol. It calls the ordinary SoapySDR API and supplies arguments selecting the `remote` driver. SoapyRemote handles the control and sample-transport protocols underneath.

## 3. Important division of responsibility

### Server process

`SoapySDRServer` has a deliberately small command interface. Its main job is to bind to a network address and export locally installed SoapySDR devices. Its documented command-line options are essentially `--bind` and `--help`; the default service port is `55132`.

The server does not normally receive commands such as:

* Tune to 100 MHz.
* Set the sample rate to 2.048 MS/s.
* Enable AGC.
* Start receiving samples.

Those operations are issued by the SoapySDR client—in this case, the Rust program.

### Rust client

The Rust program:

1. Selects a remote server.
2. Selects an SDR driver and optionally a particular serial number.
3. Opens the remote device.
4. Sets frequency, gain, bandwidth, antenna, and sample rate.
5. Creates and activates an RX or TX stream.
6. Reads or writes IQ samples.
7. Deactivates the stream and closes the device.

## 4. Phase 1: verify the local installation

Before starting SoapyRemote, confirm that the hardware works through SoapySDR directly.

```bash
command -v SoapySDRServer
SoapySDRServer --help

SoapySDRUtil --info
SoapySDRUtil --find
```

Test each installed driver individually:

```bash
SoapySDRUtil --find="driver=rtlsdr"
SoapySDRUtil --find="driver=airspy"
SoapySDRUtil --find="driver=airspyhf"
SoapySDRUtil --find="driver=hackrf"
```

Probe each connected device:

```bash
SoapySDRUtil --probe="driver=rtlsdr"
SoapySDRUtil --probe="driver=airspy"
SoapySDRUtil --probe="driver=airspyhf"
SoapySDRUtil --probe="driver=hackrf"
```

The probe output is useful because supported sample rates, gain elements, antennas, frequency ranges, and bandwidth settings vary by radio and model. Avoid assuming that all three devices support the same settings.

Also record each device's identifying arguments, especially its serial number. These will later allow a client to select one particular radio when multiple radios use the same driver.

## 5. Phase 2: use systemd to manage the server

### 5.1 Verify the installed unit

SoapyRemote's build configuration installs a systemd service by default unless `ENABLE_SYSTEMD` was disabled during CMake configuration. It also installs a sysctl file that raises the maximum network socket buffers.

Run:

```bash
sudo systemctl daemon-reload

systemctl list-unit-files | grep -i soapysdr
systemctl cat SoapySDRServer.service
```

The supplied service starts:

```text
SoapySDRServer --bind
```

It is configured to restart on failure and permits elevated real-time priority.

### 5.2 Start and enable the service

```bash
sudo systemctl enable --now SoapySDRServer.service
```

Check its status:

```bash
systemctl status SoapySDRServer.service
```

Follow its logs:

```bash
journalctl -u SoapySDRServer.service -f
```

Other useful operations are:

```bash
sudo systemctl restart SoapySDRServer.service
sudo systemctl stop SoapySDRServer.service
sudo systemctl start SoapySDRServer.service
sudo systemctl disable --now SoapySDRServer.service
```

### 5.3 Confirm the listening socket

```bash
sudo ss -ltnp | grep 55132
```

With the unmodified service, the server normally binds to all available interfaces. The server supports explicit IPv4 and IPv6 bind addresses as well as a custom port.

## 6. Phase 3: initially bind the server to localhost

Since the first Rust clients will run on the same computer, bind the server to loopback rather than exposing it to the LAN.

First find the executable path:

```bash
command -v SoapySDRServer
```

It will commonly be something such as:

```text
/usr/local/bin/SoapySDRServer
```

Create a systemd override:

```bash
sudo systemctl edit SoapySDRServer.service
```

Enter the following, replacing the executable path if necessary:

```ini
[Service]
ExecStart=
ExecStart=/usr/local/bin/SoapySDRServer --bind=127.0.0.1:55132
```

Apply it:

```bash
sudo systemctl daemon-reload
sudo systemctl restart SoapySDRServer.service
systemctl status SoapySDRServer.service
```

Verify the bind address:

```bash
sudo ss -ltnp | grep 55132
```

Expected result:

```text
127.0.0.1:55132
```

This is preferable during development because no other computer can connect to the server.

To review the combined original unit and override:

```bash
systemctl cat SoapySDRServer.service
```

## 7. Phase 4: test the remote interface locally

Even though the SDR and client are on the same computer, explicitly select the SoapyRemote client module.

### Find every remotely exported device

```bash
SoapySDRUtil --find="driver=remote,remote=127.0.0.1:55132"
```

Using `driver=remote` is important on this computer because the local RTL-SDR, Airspy, and HackRF drivers are also installed. It prevents device enumeration from silently selecting the hardware directly instead of going through SoapyRemote. The `remote:driver` key filters the drivers on the server side.

### Find only the RTL-SDR

```bash
SoapySDRUtil --find="driver=remote,remote=127.0.0.1:55132,remote:driver=rtlsdr"
```

### Find only the Airspy

```bash
SoapySDRUtil --find="driver=remote,remote=127.0.0.1:55132,remote:driver=airspy"
```

### Find only the HackRF

```bash
SoapySDRUtil --find="driver=remote,remote=127.0.0.1:55132,remote:driver=hackrf"
```

### Probe a remote RTL-SDR

```bash
SoapySDRUtil --probe="driver=remote,remote=127.0.0.1:55132,remote:driver=rtlsdr"
```

Equivalent commands can be used for Airspy and HackRF.

### Select one particular serial number

After obtaining the serial number from `--find`, add it as a remote device argument:

```bash
SoapySDRUtil --probe="driver=remote,remote=127.0.0.1:55132,remote:driver=rtlsdr,remote:serial=00000001"
```

The `remote:` prefix causes an argument to be applied to the device on the server, after which the prefix is removed before the hardware driver receives it.

## 8. Bash control script

Create `~/bin/soapyremotectl`:

```bash
#!/usr/bin/env bash

set -euo pipefail

SERVICE="${SOAPYREMOTE_SERVICE:-SoapySDRServer.service}"
HOST="${SOAPYREMOTE_HOST:-127.0.0.1}"
PORT="${SOAPYREMOTE_PORT:-55132}"

usage() {
    cat <<EOF
Usage:
  soapyremotectl start
  soapyremotectl stop
  soapyremotectl restart
  soapyremotectl enable
  soapyremotectl disable
  soapyremotectl status
  soapyremotectl logs
  soapyremotectl sockets
  soapyremotectl find [rtlsdr|airspy|hackrf]
  soapyremotectl probe <rtlsdr|airspy|hackrf> [serial]

Environment:
  SOAPYREMOTE_HOST       Server hostname or IP
  SOAPYREMOTE_PORT       Server port, default 55132
  SOAPYREMOTE_SERVICE    systemd service name
EOF
}

remote_args() {
    local driver="${1:-}"
    local serial="${2:-}"
    local args="driver=remote,remote=${HOST}:${PORT}"

    if [[ -n "$driver" ]]; then
        args+=",remote:driver=${driver}"
    fi

    if [[ -n "$serial" ]]; then
        args+=",remote:serial=${serial}"
    fi

    printf '%s' "$args"
}

command="${1:-}"

case "$command" in
    start)
        sudo systemctl start "$SERVICE"
        ;;

    stop)
        sudo systemctl stop "$SERVICE"
        ;;

    restart)
        sudo systemctl restart "$SERVICE"
        ;;

    enable)
        sudo systemctl enable --now "$SERVICE"
        ;;

    disable)
        sudo systemctl disable --now "$SERVICE"
        ;;

    status)
        systemctl status "$SERVICE" --no-pager
        ;;

    logs)
        journalctl -u "$SERVICE" -f
        ;;

    sockets)
        sudo ss -tunap | grep -E 'SoapySDRServer|:55132' || true
        ;;

    find)
        driver="${2:-}"
        SoapySDRUtil --find="$(remote_args "$driver")"
        ;;

    probe)
        driver="${2:-}"
        serial="${3:-}"

        if [[ -z "$driver" ]]; then
            echo "A driver must be specified." >&2
            usage
            exit 2
        fi

        SoapySDRUtil --probe="$(remote_args "$driver" "$serial")"
        ;;

    *)
        usage
        exit 2
        ;;
esac
```

Install it:

```bash
mkdir -p ~/bin
chmod +x ~/bin/soapyremotectl
```

Examples:

```bash
soapyremotectl status
soapyremotectl logs
soapyremotectl find
soapyremotectl find rtlsdr
soapyremotectl probe airspy
soapyremotectl restart
```

Later, from a client computer:

```bash
SOAPYREMOTE_HOST=192.168.1.50 soapyremotectl find hackrf
```

This script uses systemd for server lifecycle management and `SoapySDRUtil` for functional testing. It does not duplicate server-management logic in Python.

## 9. Phase 5: create the initial Rust client

The current `soapysdr` Rust crate provides `Device`, device enumeration, RX and TX streams, frequency control, gain control, bandwidth control, and sample-rate control. Version `0.5.1` documents support for Ubuntu 24.04 and links against the installed SoapySDR library.

### 9.1 System development packages

On the Rust client computer, install:

```bash
sudo apt install libsoapysdr-dev pkg-config
```

When the client moves to another computer, it needs:

* SoapySDR.
* The SoapyRemote client plugin.
* The SoapySDR development library for compiling the Rust crate.

It does **not** need the RTL-SDR, Airspy, or HackRF hardware drivers unless SDR hardware is also attached to the client computer. The actual hardware drivers belong on the server.

### 9.2 Create the project

```bash
cargo new soapyremote-rx
cd soapyremote-rx
```

Use this `Cargo.toml`:

```toml
[package]
name = "soapyremote-rx"
version = "0.1.0"
edition = "2024"

[dependencies]
soapysdr = "0.5.1"
num-complex = "0.4"
```

The current crate declares Rust 1.85 or later.

### 9.3 Minimal Rust receiver

Replace `src/main.rs` with:

```rust
use num_complex::Complex;
use soapysdr::Direction::Rx;
use std::env;
use std::error::Error;
use std::time::{Duration, Instant};

fn main() -> Result<(), Box<dyn Error>> {
    let server = env::var("SOAPYREMOTE_SERVER")
        .unwrap_or_else(|_| "127.0.0.1:55132".to_owned());

    let driver = env::var("SOAPYREMOTE_DRIVER")
        .unwrap_or_else(|_| "rtlsdr".to_owned());

    let frequency_hz = env_f64("SOAPYREMOTE_FREQUENCY", 100_000_000.0)?;
    let sample_rate = env_f64("SOAPYREMOTE_SAMPLE_RATE", 2_048_000.0)?;
    let gain_db = env_f64("SOAPYREMOTE_GAIN", 20.0)?;

    let device_args = format!(
        "driver=remote,remote={server},remote:driver={driver}"
    );

    println!("Opening: {device_args}");

    let device = soapysdr::Device::new(device_args)?;
    let channel = 0;

    device.set_sample_rate(Rx, channel, sample_rate)?;
    device.set_frequency(Rx, channel, frequency_hz, ())?;

    if device.has_gain_mode(Rx, channel)? {
        println!("Enabling automatic gain control");
        device.set_gain_mode(Rx, channel, true)?;
    } else {
        println!("Setting gain to {gain_db} dB");
        device.set_gain(Rx, channel, gain_db)?;
    }

    /*
     * The Rust application requests Complex<f32> samples locally.
     * SoapyRemote transports CS16 over the link and performs the
     * required conversion.
     */
    let stream_args =
        "remote:prot=udp,remote:format=CS16,remote:window=33554432";

    let mut stream = device.rx_stream_args::<Complex<f32>, _>(
        &[channel],
        stream_args,
    )?;

    let mtu = stream.mtu()?;
    let mut samples = vec![Complex::new(0.0_f32, 0.0_f32); mtu];

    println!("Stream MTU: {mtu} complex samples");
    println!(
        "Receiving at {:.3} MHz centered on {:.6} MHz",
        sample_rate / 1e6,
        frequency_hz / 1e6
    );

    stream.activate(None)?;

    let run_time = Duration::from_secs(5);
    let start = Instant::now();
    let mut total_samples: u64 = 0;

    while start.elapsed() < run_time {
        let count = stream.read(
            &mut [&mut samples[..]],
            1_000_000,
        )?;

        total_samples += count as u64;

        // DSP, file output, or channel forwarding will eventually go here.
        let _latest_block = &samples[..count];
    }

    stream.deactivate(None)?;

    let elapsed = start.elapsed().as_secs_f64();

    println!(
        "Received {total_samples} complex samples in {elapsed:.3} seconds"
    );

    println!(
        "Average rate: {:.3} MS/s",
        total_samples as f64 / elapsed / 1e6
    );

    Ok(())
}

fn env_f64(name: &str, default: f64) -> Result<f64, Box<dyn Error>> {
    match env::var(name) {
        Ok(value) => Ok(value.parse::<f64>()?),
        Err(env::VarError::NotPresent) => Ok(default),
        Err(error) => Err(Box::new(error)),
    }
}
```

This follows the crate's documented model:

1. Open a `Device`.
2. Set sample rate and frequency.
3. Create an `RxStream`.
4. Activate the stream.
5. Repeatedly call `read`.
6. Deactivate the stream.

### 9.4 Run it locally

```bash
cargo run --release
```

Select another SDR:

```bash
SOAPYREMOTE_DRIVER=airspy cargo run --release
```

```bash
SOAPYREMOTE_DRIVER=hackrf cargo run --release
```

Override operating parameters:

```bash
SOAPYREMOTE_DRIVER=rtlsdr \
SOAPYREMOTE_FREQUENCY=162550000 \
SOAPYREMOTE_SAMPLE_RATE=2048000 \
SOAPYREMOTE_GAIN=25 \
cargo run --release
```

To select a serial number, extend `device_args`:

```rust
let serial = env::var("SOAPYREMOTE_SERIAL").ok();

let mut device_args =
    format!("driver=remote,remote={server},remote:driver={driver}");

if let Some(serial) = serial {
    device_args.push_str(&format!(",remote:serial={serial}"));
}
```

## 10. Rust asynchronous design

The SoapySDR stream `read` operation is blocking. Do not perform long-running SDR reads directly on a Tokio worker thread.

Use this arrangement:

```text
Dedicated blocking SDR thread
        │
        │ bounded channel of IQ buffers
        ▼
Tokio DSP/file/network tasks
```

A good design is:

```rust
let (sample_tx, sample_rx) = tokio::sync::mpsc::channel(8);

let radio_task = tokio::task::spawn_blocking(move || {
    // Open Device and RxStream inside this closure.
    // Read IQ blocks.
    // Send completed buffers through sample_tx.blocking_send().
});
```

Recommendations:

* Give each active radio stream its own blocking worker.
* Let the worker own its `Device` and `RxStream`.
* Use a bounded channel rather than an unlimited queue.
* Decide explicitly whether to block or discard old sample buffers when DSP falls behind.
* Send control commands to the radio worker through a separate channel.
* Keep frequency and gain changes serialized through the worker that owns the device.

A future command enum could look like:

```rust
enum RadioCommand {
    SetFrequency(f64),
    SetSampleRate(f64),
    SetGain(f64),
    SetAutomaticGain(bool),
    Start,
    Stop,
    Shutdown,
}
```

## 11. Stream transport choices

SoapyRemote uses TCP for its control/RPC connection. The actual high-rate sample stream uses a separate transport. UDP is the default; TCP may be selected when reliability is more important than maximum throughput.

### Recommended starting settings

```text
remote:prot=udp
remote:format=CS16
remote:window=33554432
```

### UDP

Use UDP when:

* The server and client are on the same computer.
* The computers have a reliable wired LAN.
* Sustained sample throughput matters.
* Occasional sample loss is preferable to delayed data.

### TCP

Use TCP when:

* Every sample must be delivered.
* Some additional latency is acceptable.
* The sample rate is low enough for TCP retransmissions and flow control.

Rust stream argument:

```rust
let stream_args =
    "remote:prot=tcp,remote:format=CS16,remote:window=33554432";
```

Do not assume TCP automatically gives a better real-time SDR result. A retransmitted old sample may be less useful to a live receiver than a dropped sample.

## 12. Sample format and network bandwidth

A complex sample contains both an I and a Q value.

Approximate transport bandwidth before Ethernet, IP, UDP/TCP, and SoapyRemote overhead is:

```text
CF32: sample rate × 8 bytes
CS16: sample rate × 4 bytes
CS8:  sample rate × 2 bytes
```

Examples:

| Sample rate |         CF32 |        CS16 |         CS8 |
| ----------: | -----------: | ----------: | ----------: |
|  2.048 MS/s | 131.1 Mbit/s | 65.5 Mbit/s | 32.8 Mbit/s |
|     10 MS/s |   640 Mbit/s |  320 Mbit/s |  160 Mbit/s |
|     20 MS/s |  1.28 Gbit/s |  640 Mbit/s |  320 Mbit/s |

Start with `CS16`. It substantially reduces network traffic while retaining more precision than `CS8`. SoapyRemote can transport CS16 or CS8 while converting to floating-point samples for the local application.

For Airspy and HackRF at higher sample rates:

* Prefer wired gigabit Ethernet.
* Avoid Wi-Fi for initial performance testing.
* Do not request the highest available sample rate until lower rates are stable.
* Measure actual received sample rate and overflows.
* Consider CS8 only after checking whether its reduced precision is acceptable.

Leave `remote:mtu` at its default initially. Change it only when jumbo frames are configured and verified end-to-end on every interface and switch.

## 13. Socket-buffer verification

The SoapyRemote source installation normally installs settings that raise these limits to approximately 100 MB:

```text
net.core.rmem_max
net.core.wmem_max
```

Check them:

```bash
sysctl net.core.rmem_max
sysctl net.core.wmem_max
```

The expected installed values are:

```text
net.core.rmem_max = 104857600
net.core.wmem_max = 104857600
```

Apply installed sysctl files immediately when necessary:

```bash
sudo sysctl --system
```

The larger limits permit `remote:window` to request a larger socket buffer. The server or client will report a warning when the requested buffer exceeds the operating-system limit.

## 14. Phase 6: move the client to another LAN computer

### 14.1 Give the server a stable address

Use either:

* A static IP address, or
* A DHCP reservation.

Example:

```text
192.168.1.50
```

An explicit address is easier to debug and automate than relying only on discovery.

### 14.2 Change the server bind address

Edit the systemd override:

```bash
sudo systemctl edit SoapySDRServer.service
```

Use:

```ini
[Service]
ExecStart=
ExecStart=/usr/local/bin/SoapySDRServer --bind=192.168.1.50:55132
```

Then:

```bash
sudo systemctl daemon-reload
sudo systemctl restart SoapySDRServer.service
sudo ss -ltnp | grep 55132
```

Binding to one explicit IPv4 LAN address avoids uncertainty about which interface or IP version is being used.

### 14.3 Test from the client computer

Install SoapySDR, SoapyRemote, and the Rust build dependencies on the client.

Then run:

```bash
SoapySDRUtil --find="driver=remote,remote=192.168.1.50:55132"
```

Probe a particular radio:

```bash
SoapySDRUtil --probe="driver=remote,remote=192.168.1.50:55132,remote:driver=airspy"
```

Run the Rust program:

```bash
SOAPYREMOTE_SERVER=192.168.1.50:55132 \
SOAPYREMOTE_DRIVER=airspy \
cargo run --release
```

## 15. Discovery with Avahi

SoapyRemote can advertise and discover servers automatically. The project recommends Avahi on Ubuntu for discovery.

Check Avahi:

```bash
systemctl status avahi-daemon
```

Browse for SoapyRemote services:

```bash
avahi-browse -rt _soapy._tcp
```

Try SoapySDR discovery without an explicit host:

```bash
SoapySDRUtil --find="driver=remote"
```

Recommended policy:

* Use discovery for interactive experiments.
* Use an explicit hostname or IP address in production Rust configuration.
* Use a DHCP reservation so that the address remains stable.
* Retain discovery as a diagnostic tool.

## 16. Firewall and security plan

The documented server interface does not provide authentication, authorization, or encryption options. Its RPC and streaming traffic is described as TCP and UDP transport. Therefore, treat SoapyRemote as a **trusted-network protocol**, not an Internet-facing service. This is an inference from the documented command options and protocol implementation.

### Rules

1. Bind only to `127.0.0.1` during local development.
2. Later bind only to the required LAN address.
3. Never forward port `55132` through the Internet router.
4. Do not bind it to a public interface.
5. Restrict access with the host firewall or a dedicated SDR VLAN.
6. Use a VPN between networks rather than exposing SoapyRemote publicly.

SoapyRemote creates separate high-bandwidth stream and status sockets, and those sockets can use dynamically selected ports. Project diagnostic output shows client and server stream endpoints using negotiated ephemeral ports rather than only port `55132`.

Consequently, allowing only TCP port `55132` may permit discovery and control but still prevent sample streaming.

For an initial trusted-LAN test with UFW, allow traffic only from the exact client computer:

```bash
sudo ufw allow in on <LAN_INTERFACE> from <CLIENT_IP>
```

For example:

```bash
sudo ufw allow in on enp3s0 from 192.168.1.42
```

This is broader than a single-port rule, but it is restricted to one client address and one interface. Inspect actual connections while streaming:

```bash
sudo ss -tunap | grep Soapy
```

Or:

```bash
sudo tcpdump -ni enp3s0 host 192.168.1.42
```

After identifying the actual behavior, tighten the network policy where practical.

## 17. Optional service hardening

The supplied systemd unit does not specify a `User`, so a system service normally runs as root.

For initial testing, use the supplied unit so USB permissions are not another source of failure.

After all three radios work, consider running the service under a dedicated account:

```bash
sudo useradd \
    --system \
    --no-create-home \
    --shell /usr/sbin/nologin \
    soapyremote
```

The exact supplementary USB group depends on the installed udev rules. Inspect the devices before changing the service:

```bash
lsusb
ls -l /dev/bus/usb/*/*
```

Then create a service override similar to:

```ini
[Service]
User=soapyremote
Group=soapyremote
SupplementaryGroups=plugdev
```

Test each SDR after making this change. Revert the override if the installed udev rules use a different group.

## 18. Multiple-device policy

Use an explicit device selection string rather than assuming enumeration order.

Preferred order of specificity:

```text
remote server
    + remote driver
    + remote serial number
```

Example:

```text
driver=remote,
remote=192.168.1.50:55132,
remote:driver=rtlsdr,
remote:serial=00000001
```

Do not let two independent client programs attempt to reconfigure the same physical SDR simultaneously unless the particular driver and application design have been tested for that use. A simple first design is one owning process per physical radio.

## 19. Troubleshooting sequence

### Server will not start

```bash
systemctl status SoapySDRServer.service
journalctl -u SoapySDRServer.service -n 100 --no-pager
command -v SoapySDRServer
systemctl cat SoapySDRServer.service
```

Check for:

* Incorrect executable path in the override.
* Port `55132` already in use.
* Missing Avahi service.
* A stale systemd configuration.

### Direct device works but remote device is not found

```bash
sudo ss -ltnp | grep 55132
SoapySDRUtil --find="driver=remote,remote=127.0.0.1:55132"
journalctl -u SoapySDRServer.service -f
```

Use an explicit server address rather than automatic discovery.

### Device is found but cannot be opened

Look for:

* Another application already using the SDR.
* USB permission problems.
* Incorrect driver or serial selection.
* A driver initialization error in the server journal.

### Device opens but no samples arrive

Check:

* Host firewall rules.
* Negotiated UDP/TCP stream sockets.
* Unsupported sample rate.
* Excessive sample rate for the network.
* Incorrect antenna selection.
* Buffer-size warnings.
* Stream read timeouts.

Temporarily test TCP transport:

```text
remote:prot=tcp
```

If TCP works while UDP does not, inspect firewall and UDP routing.

### Rust client receives fewer samples than expected

Check:

* Whether the Rust processing loop is too slow.
* Whether disk output blocks the radio thread.
* Whether a bounded queue is constantly full.
* Network capacity.
* `remote:format`.
* Socket-buffer sizes.
* Driver overflow messages.

## 20. Implementation milestones

### Milestone 1: direct hardware verification

* RTL-SDR works through `SoapySDRUtil`.
* Airspy works through `SoapySDRUtil`.
* HackRF works through `SoapySDRUtil`.
* Serial numbers and supported settings are recorded.

### Milestone 2: local SoapyRemote verification

* Server is managed with systemd.
* Server binds to `127.0.0.1:55132`.
* All devices appear through `driver=remote`.
* Each device can be probed remotely.

### Milestone 3: Rust proof of concept

* Rust client opens the RTL-SDR through SoapyRemote.
* Client receives samples for at least five seconds.
* Measured sample count is close to the requested rate.
* Frequency, gain, and sample rate can be changed through configuration.

### Milestone 4: all three radios

* Add profiles for RTL-SDR, Airspy, and HackRF.
* Query capabilities instead of assuming common settings.
* Select devices by driver and serial.
* Record any driver-specific gain or antenna requirements.

### Milestone 5: asynchronous application architecture

* Move blocking SoapySDR operations to dedicated workers.
* Add bounded sample channels.
* Add a radio-control command channel.
* Add clean shutdown and stream deactivation.
* Add overflow and timeout reporting.

### Milestone 6: LAN operation

* Assign the server a stable LAN address.
* Bind the server to that address.
* Install SoapySDR and SoapyRemote on the client computer.
* Test `SoapySDRUtil` before testing Rust.
* Restrict firewall access to approved client addresses.
* Measure packet loss and sustained throughput over wired Ethernet.

## 21. Final recommended configuration

### Server management

Use systemd:

```bash
sudo systemctl enable --now SoapySDRServer.service
```

Use the Bash wrapper for routine operations:

```bash
soapyremotectl status
soapyremotectl logs
soapyremotectl find rtlsdr
soapyremotectl probe airspy
```

### Development bind address

```text
127.0.0.1:55132
```

### LAN bind address

```text
A fixed private address such as 192.168.1.50:55132
```

### Rust device string

```text
driver=remote,remote=192.168.1.50:55132,remote:driver=rtlsdr
```

### Starting stream transport

```text
remote:prot=udp
remote:format=CS16
remote:window=33554432
```

### Overall recommendation

Use:

* **systemd** to keep the server running and restart it after failures.
* **Bash** for operator commands and diagnostics.
* **SoapySDRUtil** as the first troubleshooting tool.
* **The Rust `soapysdr` crate** for radio configuration and sample streaming.
* **Explicit IP, driver, and serial arguments** for repeatable operation.
* **Dedicated blocking Rust workers** for SDR streams.
* **Wired Ethernet and CS16 transport** when moving to networked clients.

