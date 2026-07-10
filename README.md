ssh-keygen -t ed25519
/home/user/.ssh/github_potto216_sdr-lab

# Cause the key to be saved
git clone -c "core.sshCommand=ssh -i ~/.ssh/github_potto216_sdr-lab" git@github.com:potto216/sdr-lab.git

