# Ubuntu SDR Setup Guide

This document describes how to set up an Ubuntu machine with SSH, Python tooling, SoapySDR, SDR hardware drivers, and SoapyRemote. It preserves specific example commands from an initial setup session, so treat paths and device-specific commands as starting points to verify on the target machine.

## Prerequisites
- Ubuntu 24.04
- Internet connectivity.
- Sudo privileges.

## 1. Update and SSH Setup
Update package lists and install SSH server:
```bash
# Command history:
ssh user@host                  # (1) SSH into the VM
ip a                           # (2) List network interfaces
sudo apt update                # (3) Update package cache
sudo apt install openssh       # (4) Install basic OpenSSH packages (client)
ls                             # (5) List current directory
sudo shutdown now              # (6) Shutdown VM
sudo apt install openssh-server# (7) Install SSH server
ip a                           # (8) Verify network interfaces/IP
```
Enable and start SSH:
```bash
sudo systemctl enable ssh
sudo systemctl start ssh
```
Verify SSH connectivity from your host machine:
```bash
ssh user@<VM_IP_ADDRESS>
```

## 2. Vim Configuration (Optional)
Customize vim settings to improve editing:
```bash
# Create or overwrite ~/.vimrc using a heredoc
cat << "EOF" > ~/.vimrc
"This should be renamed .vimrc and go in the user's home path
"Will fix the arrow issue
set nocp
"Will set the indent
set tabstop=2
""set tabstop=4
set backspace=indent,eol,start
set number
"Syntax highlighting requires full vim support
set syntax=on
EOF

# Open a test file in vim to verify configuration
vi test

# Install full vim package for enhanced features
sudo apt install vim
```

## 3. Python Environment with uv
Install `uv` to manage Python versions and virtual environments:
```bash
# In Linux
curl -LsSf https://astral.sh/uv/install.sh | sh

uv python install
```

## 4. Create Python Virtual Environment
Set up a dedicated virtual environment for SDR work:
```bash
# Prepare SDR workspace and venv
ls
mkdir -p ~/sdr
cd ~/sdr/
uv venv
ls
source .venv/bin/activate

# Install development tools and core Python packages
sudo apt install -y build-essential cmake g++ libpython3-dev swig
uv pip install --upgrade pip numpy
```

## 5. Install SoapySDR and SDR Drivers
### 5.1 SoapySDR Core
```bash
# Clone and build SoapySDR
mkdir -p ~/sdr/src
cd ~/sdr/src
git clone https://github.com/pothosware/SoapySDR.git
cd SoapySDR/
mkdir build && cd build
cmake ..
make -j$(nproc)
sudo make install
sudo ldconfig

# Verify SoapySDR installation
SoapySDRUtil --info
```

### 5.2 RTL SDR Driver Setup
```bash
cd ~/sdr/src
git clone https://gitea.osmocom.org/sdr/rtl-sdr.git
cd rtl-sdr/
mkdir build && cd build
sudo apt install -y autoconf automake libusb-1.0-0-dev libudev-dev
sudo modprobe -r dvb_usb_rtl28xxu
echo "blacklist dvb_usb_rtl28xxu" | sudo tee /etc/modprobe.d/ban-rtl.conf
cmake ../ -DINSTALL_UDEV_RULES=ON
make -j$(nproc)
sudo make install
sudo ldconfig
SoapySDRUtil --probe="driver=rtlsdr"
```

### 5.3 SoapyRTLSDR Plugin
```bash
cd ~/sdr/src
git clone https://github.com/pothosware/SoapyRTLSDR.git
cd SoapyRTLSDR/
mkdir build && cd build
cmake ..
make -j$(nproc)
sudo make install
sudo ldconfig
```

### 5.4 AirspyHF Driver Setup
```bash
cd ~/sdr/src
wget https://github.com/airspy/airspyhf/archive/master.zip -O airspyhf-master.zip
unzip airspyhf-master.zip
cd airspyhf-master/
mkdir build && cd build
cmake ../ -DINSTALL_UDEV_RULES=ON
make -j$(nproc)
sudo make install
sudo ldconfig

cd ~/sdr/src
git clone https://github.com/pothosware/SoapyAirspyHF.git
cd SoapyAirspyHF/
mkdir build && cd build
cmake ..
make -j$(nproc)
sudo make install
sudo ldconfig
SoapySDRUtil --probe="driver=airspyhf"
```

### 5.5 HackRF and SoapyHackRF Plugin
This section covers installing the HackRF host tools and the SoapyHackRF plugin.

#### 5.5.1. Install Build Dependencies  

```bash
sudo apt-get update
sudo apt-get install -y build-essential cmake libusb-1.0-0-dev pkg-config libfftw3-dev
```

#### 5.5.2. Clone and Build HackRF Host Tools
```bash
cd ~/sdr/src
git clone https://github.com/mossmann/hackrf.git
cd hackrf/host
mkdir build && cd build
cmake ../ -DINSTALL_UDEV_RULES=ON
make -j$(nproc)
sudo make install
sudo ldconfig
```
#### 5.5.3. Verify UDEV Rules
```bash
cat /etc/udev/rules.d/53-hackrf.rules
```
#### 5.5.4. Clone and Build SoapyHackRF Plugin
```bash
cd ~/sdr/src
git clone https://github.com/pothosware/SoapyHackRF.git
cd SoapyHackRF
mkdir build && cd build
cmake ..
make -j$(nproc)
sudo make install
sudo ldconfig
```
#### 5.5.5. Verify HackRF Driver in SoapySDR
```bash
SoapySDRUtil --probe="driver=hackrf"
```

### 5.6 Install SoapyRemote

```bash
sudo apt-get install avahi-daemon libavahi-client-dev
```

## 6. Build SoapyRemote

The CMake build system will locate SoapySDR development files on your system. The plugin module and SoapySDRServer application will be built and installed into the SoapySDR modules directory and bin/ directory (respectively). The SoapyRemote project must be installed on both the remote and local system.

```bash
git clone https://github.com/pothosware/SoapyRemote.git
cd SoapyRemote
mkdir build
cd build
cmake ..
make
sudo make install

# Optional foreground smoke test
SoapySDRServer --bind
```

For service management, localhost binding, and local remote-device verification, continue with [soapyremote-plan.md](soapyremote-plan.md).

## Appendix: Key Driver Commands
```bash
sudo modprobe -r dvb_usb_rtl28xxu
echo "blacklist dvb_usb_rtl28xxu" | sudo tee /etc/modprobe.d/ban-rtl.conf
cmake ../ -DINSTALL_UDEV_RULES=ON && make && sudo make install && sudo ldconfig
```

