# Security

Please report a security problem privately: open the repository's **Security**
tab and choose **Report a vulnerability**. Do not open a public issue for it.

Never include real typed text, passwords or personal data in a report.

## What Qallap promises

- It uses no network. Every build checks that the program imports no networking
  library, and the installer also blocks it in Windows Firewall.
- It writes nothing you type to disk and keeps no logs.
- It does nothing in fields Windows reports as password fields.

## What it cannot promise

- Some programs, and terminal password prompts, do not say a field is secret.
  Pause Qallap there (Ctrl + Shift + F12).
- The portable version has no firewall rule.
- Converting a selection may copy it for a moment. With Windows cloud clipboard
  on, the program you copied from may sync its own copy.
- On Ubuntu nothing is copied. A selection is read from what the program reports or,
  where it reports none, from the primary selection (what a middle click pastes), and
  only when you ask for a fix. It is not kept.
