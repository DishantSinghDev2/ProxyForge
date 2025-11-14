#!/bin/bash
set -e
exec > >(tee /var/log/startup-script.log|logger -t startup-script -s 2>/dev/console) 2>&1

echo "Starting ProxyForge VM startup script..."

# --- Install Dependencies ---
apt-get update
apt-get install -y wireguard 3proxy vnstat iptables curl unattended-upgrades

# --- Configure System Performance (BBR) ---
if ! grep -q "net.core.default_qdisc=fq" /etc/sysctl.conf; then
    echo "net.core.default_qdisc=fq" >> /etc/sysctl.conf
fi
if ! grep -q "net.ipv4.tcp_congestion_control=bbr" /etc/sysctl.conf; then
    echo "net.ipv4.tcp_congestion_control=bbr" >> /etc/sysctl.conf
fi
sysctl -p

# --- Configure Firewall ---
# Allow SSH, WireGuard, and proxy ports. Deny everything else.
iptables -A INPUT -i lo -j ACCEPT
iptables -A INPUT -m conntrack --ctstate RELATED,ESTABLISHED -j ACCEPT
iptables -A INPUT -p tcp --dport 22 -j ACCEPT # SSH
iptables -A INPUT -p udp --dport 51820 -j ACCEPT # WireGuard
iptables -A INPUT -p tcp --dport 1080 -j ACCEPT # SOCKS5
iptables -A INPUT -p tcp --dport 3128 -j ACCEPT # HTTP Proxy
iptables -P INPUT DROP

# --- Download and Run vm-agent ---
# In production, you would host this binary in a secure GCS bucket.
# For this example, we assume it's publicly accessible from a build artifact URL.
VM_AGENT_URL="https://your-storage-bucket.com/vm-agent" # <--- IMPORTANT: REPLACE THIS
AGENT_PATH="/usr/local/bin/vm-agent"

echo "Downloading vm-agent from $VM_AGENT_URL..."
curl -L $VM_AGENT_URL -o $AGENT_PATH
chmod +x $AGENT_PATH

# Create systemd service for the agent
cat <<EOF > /etc/systemd/system/vm-agent.service
[Unit]
Description=ProxyForge VM Agent
After=network.target

[Service]
ExecStart=$AGENT_PATH
Restart=always
User=nobody
Group=nogroup
Environment="API_HOST=https://your-api.proxyforge.com" # <--- IMPORTANT: REPLACE THIS
Environment="INTERNAL_API_KEY=vm_agent_super_secret_key" # <--- IMPORTANT: REPLACE THIS
Environment="VM_ID=$(curl -H "Metadata-Flavor: Google" http://metadata.google.internal/computeMetadata/v1/instance/name)"

[Install]
WantedBy=multi-user.target
EOF

systemctl daemon-reload
systemctl enable vm-agent.service
systemctl start vm-agent.service

echo "vm-agent service started."

# --- Configure 3proxy (example) ---
# The vm-agent should handle dynamic configuration. This is a basic setup.
mkdir -p /etc/3proxy
cat <<EOF > /etc/3proxy/3proxy.cfg
nserver 8.8.8.8
nserver 8.8.4.4
nscache 65536
timeouts 1 5 30 60 180 1800 15 60
daemon
# log /var/log/3proxy.log
users $$:$$:admin # Placeholder, agent should set this
auth strong
allow admin
socks -p1080
http -p3128
EOF
# 3proxy /etc/3proxy/3proxy.cfg

echo "ProxyForge VM setup complete."