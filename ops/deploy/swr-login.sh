#!/usr/bin/env bash
# Run interactively on the private host, once per pull-credential rotation.
set +x
set -euo pipefail
umask 077
[[ $EUID == 0 && -t 0 ]] || { echo 'Use an interactive root console.' >&2; exit 1; }
read -r release < /root/.local/state/rust-blog-private/releases
registry=${release%%/*}
[[ $registry =~ ^swr\.([a-z0-9-]+)\.myhuaweicloud\.com$ ]] || exit 1
region=${BASH_REMATCH[1]}
tmp=$(mktemp -d /run/rust-blog-login.XXXXXXXX)
trap 'rm -rf -- "$tmp"' EXIT

read -rs -p "SWR pull login for $region (username and password, hidden): " user password
echo
if [[ $user != "$region@"* || ! ${user#*@} =~ ^[A-Za-z0-9]{12,64}$ || ! $password =~ ^[0-9a-f]{64}$ ]]; then
    echo 'Invalid login format. Nothing saved.' >&2
    exit 1
fi
printf '%s' "$password" | docker --config "$tmp" login "$registry" -u "$user" --password-stdin
unset user password
systemd-creds encrypt --with-key=host --name=config.json "$tmp/config.json" "$tmp/encrypted"
mkdir -p /etc/credstore.encrypted
install -m 0600 "$tmp/encrypted" /etc/credstore.encrypted/rust-blog-swr
echo 'Encrypted SWR login installed.'
