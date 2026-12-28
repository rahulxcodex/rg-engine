#!/usr/bin/env node
/**
 * Validates Second Bell QA ledger JSON against Second-Bell-AAA-9-Quality-Plan.md rules.
 *
 * Usage:
 *   node qa/validate_ledger.mjs [path/to/ledger.json] [--commit <sha>] [--required 016,017,...] [--strict]
 */
import fs from 'node:fs';
import path from 'node:path';
import { execSync } from 'node:child_process';

export const PHASE_02_IDS = Array.from({ length: 15 }, (_, i) => String(16 + i).padStart(3, '0'));
export const PHASE_03_IDS = Array.from({ length: 12 }, (_, i) => String(31 + i).padStart(3, '0'));
export const PHASE_04_IDS = Array.from({ length: 15 }, (_, i) => String(43 + i).padStart(3, '0'));
export const PHASE_05_IDS = Array.from({ length: 15 }, (_, i) => String(58 + i).padStart(3, '0'));
export const PHASE_06_IDS = Array.from({ length: 12 }, (_, i) => String(73 + i).padStart(3, '0'));
export const PHASE_07_IDS = Array.from({ length: 10 }, (_, i) => String(85 + i).padStart(3, '0'));
export const PHASE_08_IDS = Array.from({ length: 10 }, (_, i) => String(104 + i).padStart(3, '0'));
export const PHASE_09_IDS = [
  ...Array.from({ length: 9 }, (_, i) => String(95 + i).padStart(3, '0')),
  ...Array.from({ length: 11 }, (_, i) => String(114 + i).padStart(3, '0')),
];
export const PHASE_10_IDS = Array.from({ length: 12 }, (_, i) => String(125 + i).padStart(3, '0'));
export const PHASE_11_IDS = Array.from({ length: 14 }, (_, i) => String(137 + i).padStart(3, '0'));
export const PHASE_12_IDS = Array.from({ length: 10 }, (_, i) => String(151 + i).padStart(3, '0'));
export const ALL_PHASE_IDS = [
  ...PHASE_02_IDS, ...PHASE_03_IDS, ...PHASE_04_IDS, ...PHASE_05_IDS,
  ...PHASE_06_IDS, ...PHASE_07_IDS, ...PHASE_08_IDS, ...PHASE_09_IDS,
  ...PHASE_10_IDS, ...PHASE_11_IDS, ...PHASE_12_IDS,
];

const REQUIRED_FIELDS = [
  'phase', 'item', 'status', 'commit', 'profile', 'host', 'fixture', 'seed',
  'tools', 'commands', 'asset_hashes', 'baseline', 'metric', 'unit',
  'target', 'observed', 'sample_count', 'checks', 'evidence', 'defects',
  'attempts', 'reviewer', 'score', 'next_action',
];

const VALID_STATUSES = new Set(['PASS', 'FAIL', 'UNVERIFIED', 'BLOCKED']);

/**
 * Validates an array of QA ledger records. Returns { ok, errors, warnings, summary }.
 */
export function validateLedger(records, options = {}) {
  const {
    expectedCommit = null,
    requiredIds = ALL_PHASE_IDS,
    baseDir = process.cwd(),
    checkFiles = true,
    strict = false,
    allowSynthetic = false,
  } = options;

  const errors = [];
  const warnings = [];

  if (!Array.isArray(records)) {
    return { ok: false, errors: ['Ledger root must be an array of records'], warnings, summary: null };
  }

  const seenIds = new Set();
  const byItem = new Map();

  for (let idx = 0; idx < records.length; idx++) {
    const rec = records[idx];
    const tag = rec && rec.item ? `item ${rec.item} (record #${idx})` : `record #${idx}`;

    if (!rec || typeof rec !== 'object') {
      errors.push(`${tag}: record must be an object`);
      continue;
    }

    if (rec.synthetic && !allowSynthetic) {
      errors.push(`${tag}: synthetic record is excluded from release reports`);
    }

    for (const field of REQUIRED_FIELDS) {
      if (!(field in rec)) errors.push(`${tag}: missing required field "${field}"`);
    }

    const phase = PHASE_02_IDS.includes(rec.item) ? 'P02'
      : PHASE_03_IDS.includes(rec.item) ? 'P03'
      : PHASE_04_IDS.includes(rec.item) ? 'P04'
      : PHASE_05_IDS.includes(rec.item) ? 'P05'
      : PHASE_06_IDS.includes(rec.item) ? 'P06'
      : PHASE_07_IDS.includes(rec.item) ? 'P07'
      : PHASE_08_IDS.includes(rec.item) ? 'P08'
      : PHASE_09_IDS.includes(rec.item) ? 'P09'
      : PHASE_10_IDS.includes(rec.item) ? 'P10'
      : PHASE_11_IDS.includes(rec.item) ? 'P11'
      : PHASE_12_IDS.includes(rec.item) ? 'P12' : null;
    if (phase && rec.phase !== phase) errors.push(`${tag}: expected phase ${phase}`);

    const dedupKey = `${rec.phase}:${rec.item}:${rec.metric}:${rec.host}:${rec.seed}`;
    if (seenIds.has(dedupKey)) {
      errors.push(`${tag}: duplicate record key "${dedupKey}"`);
    }
    seenIds.add(dedupKey);

    if (!VALID_STATUSES.has(rec.status)) {
      errors.push(`${tag}: invalid status "${rec.status}"`);
    }

    if (expectedCommit && rec.commit && rec.commit !== expectedCommit) {
      errors.push(`${tag}: stale commit "${rec.commit}" (expected "${expectedCommit}")`);
    }
    if (rec.status === 'PASS' && !rec.commit) {
      errors.push(`${tag}: PASS record requires a commit SHA`);
    }

    if (!rec.unit || typeof rec.unit !== 'string' || !rec.unit.trim()) {
      errors.push(`${tag}: missing or empty unit`);
    }

    if (!Array.isArray(rec.checks) || rec.checks.length !== 10) {
      errors.push(`${tag}: checks must be an array of exactly 10 entries`);
    } else {
      let trueCount = 0;
      let mandatoryFailedOrNull = false;
      for (let c = 0; c < 10; c++) {
        const val = rec.checks[c];
        if (val !== null && typeof val !== 'boolean') {
          errors.push(`${tag}: checks[${c}] must be boolean or null (got ${typeof val})`);
        }
        if (val === true) trueCount++;
        if (c < 9 && val !== true) mandatoryFailedOrNull = true;
      }

      const maxAllowed = mandatoryFailedOrNull ? Math.min(8, trueCount) : trueCount;
      if (typeof rec.score !== 'number' || !Number.isInteger(rec.score) || rec.score < 0 || rec.score > 10) {
        errors.push(`${tag}: score must be integer 0..10 (got ${rec.score})`);
      } else if (rec.score > maxAllowed) {
        errors.push(
          `${tag}: unsupported score ${rec.score} (max allowed ${maxAllowed}; trueCount=${trueCount}, mandatoryIncomplete=${mandatoryFailedOrNull})`
        );
      }

      if (rec.status === 'PASS' && rec.score < 9) {
        errors.push(`${tag}: status PASS requires score >= 9 (got ${rec.score})`);
      }
      if (rec.status === 'PASS' && mandatoryFailedOrNull) {
        errors.push(`${tag}: status PASS requires all mandatory checks 1..9 to be true`);
      }
    }

    // Threshold check when comparator is provided
    if (rec.status === 'PASS' && rec.observed !== null && rec.target !== null && rec.comparator) {
      const ok = compareThreshold(rec.observed, rec.target, rec.comparator);
      if (!ok) {
        errors.push(`${tag}: observed (${rec.observed}) fails threshold ${rec.comparator} ${rec.target}`);
      }
    }

    // Unresolved critical/major blocker check
    if (Array.isArray(rec.defects)) {
      const openBlockers = rec.defects.filter(
        (d) => d && (d.severity === 'critical' || d.severity === 'major') && d.status !== 'resolved'
      );
      if (openBlockers.length > 0 && rec.status === 'PASS') {
        errors.push(`${tag}: PASS with ${openBlockers.length} unresolved critical/major defect(s)`);
      }
    }

    // Evidence link check
    if (!Array.isArray(rec.evidence)) {
      errors.push(`${tag}: evidence must be an array`);
    } else if (rec.status === 'PASS' && rec.evidence.length === 0) {
      errors.push(`${tag}: PASS record requires at least one evidence link`);
    } else if (checkFiles) {
      for (const ev of rec.evidence) {
        if (typeof ev !== 'string' || !ev.trim()) {
          errors.push(`${tag}: invalid evidence entry "${ev}"`);
          continue;
        }
        const resolved = path.resolve(baseDir, ev);
        if (!fs.existsSync(resolved)) {
          errors.push(`${tag}: missing evidence file "${ev}"`);
        }
      }
    }

    if (!byItem.has(rec.item)) byItem.set(rec.item, []);
    byItem.get(rec.item).push(rec);
  }

  for (const id of requiredIds) {
    if (!byItem.has(id)) {
      errors.push(`absent required item ID "${id}"`);
    }
  }

  // Aggregate per-item minimum score
  const itemScores = {};
  for (const [item, recs] of byItem.entries()) {
    itemScores[item] = Math.min(...recs.map((r) => (typeof r.score === 'number' ? r.score : 0)));
  }
  const scores = Object.values(itemScores);
  const phaseScore = scores.length ? Math.min(...scores) : 0;
  const verifiedCount = requiredIds.filter((id) => {
    const recs = byItem.get(id);
    return recs && recs.every((r) => r.status === 'PASS' && r.score >= 9);
  }).length;

  if (strict && verifiedCount !== requiredIds.length) {
    errors.push(`Only ${verifiedCount}/${requiredIds.length} required items verified`);
  }
  return {
    ok: errors.length === 0,
    errors,
    warnings,
    summary: {
      total_records: records.length,
      required_items: requiredIds.length,
      verified_items: verifiedCount,
      phase_score: phaseScore,
      item_scores: itemScores,
    },
  };
}

function compareThreshold(observed, target, comparator) {
  if (typeof observed === 'number' && typeof target === 'number') {
    switch (comparator) {
      case '<=': return observed <= target;
      case '<': return observed < target;
      case '>=': return observed >= target;
      case '>': return observed > target;
      case '==': return observed === target;
      default: return false;
    }
  }
  if (comparator === '==') return observed === target;
  return false;
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const args = process.argv.slice(2);
  let ledgerPath = 'qa/ledger.json';
  let expectedCommit = null;
  let requiredIds = ALL_PHASE_IDS;
  let strict = false;
  let checkFiles = true;
  let allowSynthetic = false;

  for (let i = 0; i < args.length; i++) {
    if (args[i] === '--commit') expectedCommit = args[++i];
    else if (args[i] === '--required') requiredIds = args[++i].split(',').filter(Boolean);
    else if (args[i] === '--strict') strict = true;
    else if (args[i] === '--no-file-check') checkFiles = false;
    else if (args[i] === '--allow-synthetic') allowSynthetic = true;
    else if (args[i] === '--head') expectedCommit = execSync('git rev-parse --short HEAD').toString().trim();
    else ledgerPath = args[i];
  }

  const raw = JSON.parse(fs.readFileSync(ledgerPath, 'utf8'));
  const result = validateLedger(raw, {
    expectedCommit,
    requiredIds,
    baseDir: path.dirname(path.resolve(ledgerPath)),
    checkFiles,
    strict,
    allowSynthetic,
  });

  if (!result.ok) {
    console.error(`LEDGER VALIDATION FAILED (${result.errors.length} error(s)):`);
    for (const err of result.errors) console.error('  -', err);
    process.exit(1);
  }
  console.log('LEDGER VALIDATION OK:', JSON.stringify(result.summary));
}
