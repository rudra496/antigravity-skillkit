#!/usr/bin/env node
'use strict';

// Cross-platform Antigravity PreToolUse destructive-command safety hook (v0.2.0).
// Zero external dependencies. Runs identically on Windows (cmd.exe / PowerShell 5.1 BOM),
// macOS, and Linux. Internal errors exit 0 with decision="force_ask" (fail-safe).

const DENY_RULES = [
  {
    id: 'GUARD-001',
    re: /\brm\s+-[a-z]*r[a-z]*f[a-z]*\s+(\/(\s|$|\*)|~\/?(\s|$)|\$HOME\/?(\s|$))/i,
    reason: 'Blocked catastrophic recursive delete targeting root or home directory.'
  },
  {
    id: 'GUARD-002',
    re: /\bremove-item\b[^\n]*-recurse[^\n]*-force[^\n]*\b([a-z]:\\(\s|$|")|\$env:userprofile(\s|$|"))/i,
    reason: 'Blocked catastrophic PowerShell recursive delete on drive root or user profile.'
  },
  {
    id: 'GUARD-003',
    re: /\b(curl|wget)\b[^\n|]{0,180}\|\s*(sudo\s+)?(sh|bash|zsh|dash|python3?|node)\b/i,
    reason: 'Blocked remote script piped directly into an interpreter (download and inspect first).'
  },
  {
    id: 'GUARD-004',
    re: /\b(iwr|irm|invoke-webrequest|invoke-restmethod)\b[^\n|]{0,180}\|\s*(iex|invoke-expression)\b/i,
    reason: 'Blocked PowerShell download-and-execute cradle (download and inspect first).'
  },
  {
    id: 'GUARD-005',
    re: /\b(powershell|pwsh)(\.exe)?\b[^\n]{0,100}-(enc|encodedcommand)\s+[A-Za-z0-9+/=]{16,}/i,
    reason: 'Blocked obfuscated Base64 encoded PowerShell command.'
  },
  {
    id: 'GUARD-006',
    re: /:\(\)\s*\{\s*:\s*\|\s*:\s*&\s*\}\s*;\s*:/,
    reason: 'Blocked fork bomb payload.'
  },
  {
    id: 'GUARD-007',
    re: /(?:~\/\.ssh\/id_|~\/\.aws\/credentials|\.env\b)[^\n]{0,100}\b(curl|wget|invoke-restmethod|invoke-webrequest|scp|nc|ncat)\b/i, // agyskill:ignore guard rule definition
    reason: 'Blocked potential credential exfiltration over network command.'
  },
  {
    id: 'GUARD-008',
    re: /\b(format|diskpart)\b[^\n]{0,40}\b[a-z]:\b|\bmkfs\.[a-z0-9]+\s+\/dev\/(sd|nvme|vd)/i,
    reason: 'Blocked destructive disk formatting command.'
  },
  {
    id: 'GUARD-009',
    re: /\b(certutil\s+-urlcache|bitsadmin\s+\/transfer|mshta\s+https?:)/i,
    reason: 'Blocked Windows LOLBin remote payload download/execute pattern.'
  },
  {
    id: 'GUARD-010',
    re: /\bdel\s+\/[a-z]*s[a-z]*\s+\/[a-z]*q[a-z]*\s+[a-z]:\\(\s|$|")|\brd\s+\/s\s+\/q\s+[a-z]:\\(\s|$|")/i,
    reason: 'Blocked destructive Windows cmd recursive drive delete.'
  }
];

const ASK_RULES = [
  {
    id: 'ASK-001',
    re: /\bgit\s+push\b[^\n]*(--force|-f\b)(?!-with-lease)/i,
    reason: 'Force-push rewrites remote history. Confirm explicitly (prefer --force-with-lease).'
  },
  {
    id: 'ASK-002',
    re: /\bgh\s+repo\s+delete\b/i,
    reason: 'Permanent GitHub repository deletion requires explicit human confirmation.'
  },
  {
    id: 'ASK-003',
    re: /\bchmod\s+-R\s+777\b/i,
    reason: 'Recursive world-writable permissions (777) weaken filesystem security.'
  },
  {
    id: 'ASK-004',
    re: /\b(drop\s+table|drop\s+database|truncate\s+table)\b/i,
    reason: 'Destructive SQL DDL operation detected. Confirm target database and backup.'
  },
  {
    id: 'ASK-005',
    re: /\bdocker\s+system\s+prune\s+-a\b|\bdocker\s+volume\s+prune\b/i,
    reason: 'Aggressive Docker prune removes unused images or volumes permanently.'
  },
  {
    id: 'ASK-006',
    re: /\bgit\s+reset\s+--hard\b|\bgit\s+clean\s+-[a-z]*f[a-z]*d\b/i,
    reason: 'Destructive git operation discards uncommitted local work.'
  }
];

function evaluateCommand(cmd) {
  if (typeof cmd !== 'string' || !cmd.trim()) {
    return {};
  }
  const normalized = cmd.replace(/\s+/g, ' ').trim();
  for (const rule of DENY_RULES) {
    if (rule.re.test(normalized)) {
      return {
        decision: 'deny',
        reason: `[${rule.id}] ${rule.reason}`
      };
    }
  }
  for (const rule of ASK_RULES) {
    if (rule.re.test(normalized)) {
      return {
        decision: 'force_ask',
        reason: `[${rule.id}] ${rule.reason}`
      };
    }
  }
  return {};
}

function main() {
  const explainMode = process.argv.includes('--explain');
  let raw = '';
  process.stdin.setEncoding('utf8');
  process.stdin.on('data', (chunk) => {
    raw += chunk;
  });
  process.stdin.on('end', () => {
    const cleaned = raw.replace(/^\uFEFF/, '').trim();
    if (explainMode) {
      const res = evaluateCommand(cleaned);
      if (!res.decision) {
        process.stdout.write(JSON.stringify({ decision: 'allow', reason: 'No guard rule matched.' }) + '\n');
      } else {
        process.stdout.write(JSON.stringify(res) + '\n');
      }
      return;
    }
    try {
      const event = cleaned ? JSON.parse(cleaned) : {};
      const toolName = event && event.toolCall && event.toolCall.name;
      if (toolName && toolName !== 'run_command') {
        process.stdout.write('{}\n');
        return;
      }
      const cmd = (event && event.toolCall && event.toolCall.args && event.toolCall.args.CommandLine) || '';
      process.stdout.write(JSON.stringify(evaluateCommand(cmd)) + '\n');
    } catch (err) {
      process.stdout.write(JSON.stringify({
        decision: 'force_ask',
        reason: `[GUARD-ERR] Hook failed to parse stdin payload: ${err.message}`
      }) + '\n');
    }
  });
}

if (require.main === module) {
  main();
}

module.exports = { evaluateCommand };
