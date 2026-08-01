# SSH Config Import

## Overview

CumaSSH can read literal host entries from the OpenSSH client config file and
turn them into profiles.

## Workflow

Open the import preview with the I key, or from the command palette. The
preview lists each candidate, shows the resolved target host, whether it will
be imported or skipped as a duplicate, and any warnings. Pattern-only entries
are listed as skipped.

Confirm to import the non-duplicate profiles, or cancel to leave the config
untouched.

## Supported directives

The importer understands the host, host name, user, port, identity file, jump
host, and the three forwarding directives. The jump host is preserved as a raw
OpenSSH option. Forwarding directives are converted into the matching profile
forwarding kinds.

## Safety rules

- Pattern-only hosts, such as wildcard entries, are skipped.
- Negated patterns are skipped.
- Existing profile names are never overwritten.
- Imported profiles are tagged and placed in a dedicated group.
- Executing commands through the OpenSSH config is skipped and reported as a
  warning.

## Limits

The importer is a convenience, not a full OpenSSH config evaluator. Included
files are not followed, match blocks are ignored, patterns do not follow
OpenSSH precedence, and unknown directives are ignored. OpenSSH remains the
source of truth when a session starts.
