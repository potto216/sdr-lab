ssh-keygen -t ed25519
# Enter file in which to save the key (/home/user/.ssh/id_ed25519): /home/user/.ssh/github_potto216_sdr-lab
# Add a github deploy key cat ~/.ssh/github_potto216_sdr-lab.pub

git clone -c "core.sshCommand=ssh -i ~/.ssh/github_potto216_sdr-lab" git@github.com:potto216/sdr-lab.git


## Rust SoapyRemote client

The `soapyremote-client/` crate implements the Rust client described in
`doc/client_plan.md`. It provides JSON configuration, structured logging,
diagnostics/list/probe commands, foreground capture, simulated-system testing,
and SigMF capture output.

```bash
cd soapyremote-client
cargo run -- config-check --json
cargo run -- capture --backend simulated --sample-rate-hz 16 --duration-seconds 1 --basename smoke
```

On a machine with SoapySDR development files installed:

```bash
sudo apt install libsoapysdr-dev pkg-config
cargo run --release --features real-soapysdr -- --backend real diagnose --json
```
