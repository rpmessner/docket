#!/bin/sh
# Run with: sh scripts/prove-phone-owner.sh /path/to/herdr-core /path/to/owner_boundary_probe
set -eu
[ "$#" -eq 2 ]
herdr=$(realpath "$1")
probe=$(realpath "$2")
script=$(realpath "$(dirname "$0")/prove_phone_owner.py")
[ "$(id -u)" -ne 0 ]
# No host home, credentials, state, runtime sockets, or networking. The namespace
# maps the caller only as scratch setup root, and real subordinate IDs for the terminals.
exec timeout 75 env -i PATH=/usr/bin unshare --user --map-root-user --map-auto \
    --setuid 0 --setgid 0 --mount \
    bwrap --unshare-pid --unshare-net --die-with-parent --ro-bind /usr /usr --symlink usr/bin /bin \
    --symlink usr/lib /lib --symlink usr/lib /lib64 --proc /proc --dev /dev \
    --size 67108864 --tmpfs /var --size 67108864 --tmpfs /tmp --dir /etc \
    --perms 0755 --dir /opt --perms 0755 --dir /opt/docket-phone \
    --perms 0755 --dir /opt/docket-phone/bin \
    --ro-bind "$herdr" /opt/docket-phone/bin/herdr-core \
    --ro-bind "$probe" /opt/docket-phone/bin/docket \
    --ro-bind "$script" /proof.py --chdir /tmp \
    --cap-add CAP_SETUID --cap-add CAP_SETGID --cap-add CAP_CHOWN \
    --cap-add CAP_DAC_OVERRIDE --cap-add CAP_SETPCAP \
    -- /usr/bin/python3 /proof.py --scratch-bootstrap
