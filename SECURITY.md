# Reporting a security issue

Use [private vulnerability reporting](https://github.com/lockvy/Sdistly/security/advisories/new) when available. If unavailable, open a minimal issue requesting a private contact without posting sensitive details. Include affected versions, platform and a sanitized reproducer privately. The current alpha line receives fixes on main.

Static and archive checks do not invoke Python. VCS clients still use their own local settings. Archive inspection does not extract files and does not enforce a universal memory or decompression limit. Apply process limits for untrusted archives. A backend can execute arbitrary code and access the account's files and network. Build isolation manages Python dependencies only. Review generated changes before committing. Reports may expose filenames.
