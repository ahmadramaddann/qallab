# Security

Please report a security problem privately: open the repository's **Security**
tab and choose **Report a vulnerability**. Do not open a public issue for it.

Never include real typed text, passwords or personal data in a report.

## What Qallab promises

- It uses no network. Every build checks that the program imports no networking
  library, and the installer also blocks it in Windows Firewall.
- It writes nothing you type to disk and keeps no logs.
- It does nothing in fields Windows reports as password fields.

## What it cannot promise

- Some programs, and terminal password prompts, do not say a field is secret.
  Pause Qallab there (Ctrl + Shift + F12).
- The portable version has no firewall rule.
- Converting a selection may copy it for a moment. With Windows cloud clipboard
  on, the program you copied from may sync its own copy.
