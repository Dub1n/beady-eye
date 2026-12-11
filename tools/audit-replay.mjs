#!/usr/bin/env node
import { readFile } from "node:fs/promises";
import path from "node:path";
import { pathToFileURL } from "node:url";

const sharedFields = ["status", "issueType", "assignee", "attemptId", "coordinator", "taskId", "childSession"];
const trackerFields = ["status", "issueType", "assignee"];
const activityFields = ["attemptId", "coordinator", "taskId", "childSession"];
const viewerOnlyFields = [
  "displayReady", "execution", "presence", "marker", "state", "activityObserved",
  "sourceObservedAt", "fresh", "outdated", "coordinatorPresence", "assigned", "live",
  "observedWorkerExecution", "observedWorkerPresence",
];
const timestamp = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})(?:\.(\d+))?(Z|([+-])(\d{2}):(\d{2}))$/;
const identity = /^[a-zA-Z0-9.-]{1,256}$/;

function normalizedTimestamp(value) {
  if (typeof value !== "string") return undefined;
  const parts = timestamp.exec(value);
  if (!parts) return undefined;
  const [, yearText, monthText, dayText, hourText, minuteText, secondText,
    fractionText, , offsetSign, offsetHourText, offsetMinuteText] = parts;
  const year = Number(yearText);
  const month = Number(monthText);
  const day = Number(dayText);
  const hour = Number(hourText);
  const minute = Number(minuteText);
  const second = Number(secondText);
  const leapYear = year % 4 === 0 && (year % 100 !== 0 || year % 400 === 0);
  const days = [31, leapYear ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
  if (!(month >= 1 && month <= 12 &&
    day >= 1 && day <= days[month - 1] &&
    hour <= 23 && minute <= 59 && second <= 59 &&
    (offsetHourText === undefined ||
      (Number(offsetHourText) <= 23 && Number(offsetMinuteText) <= 59)))) return undefined;
  const date = new Date(0);
  date.setUTCFullYear(year, month - 1, day);
  date.setUTCHours(hour, minute, second, 0);
  const offset = offsetHourText === undefined
    ? 0 : (Number(offsetHourText) * 60 + Number(offsetMinuteText)) * 60 *
      (offsetSign === "+" ? 1 : -1);
  const seconds = BigInt(date.getTime() / 1000 - offset);
  const fraction = (fractionText ?? "").replace(/0+$/, "");
  return `${seconds}:${fraction}`;
}

function validProject(value) {
  return typeof value === "string" && path.isAbsolute(value) && path.resolve(value) === value;
}

function validOptionalClaim(row, key) {
  return !Object.hasOwn(row, key) || row[key] === null || typeof row[key] === "string";
}

function readRows(text, report) {
  const rows = [];
  for (const [index, line] of text.split(/\r?\n/).entries()) {
    if (!line.trim()) continue;
    const lineNumber = index + 1;
    let value;
    try {
      value = JSON.parse(line);
    } catch (error) {
      if (!(error instanceof SyntaxError)) throw error;
      report.coverageGaps.push({ source: "unknown", line: lineNumber, reason: "invalid-json" });
      continue;
    }
    const source = value !== null && typeof value === "object" && value.kind === "viewer-observation"
      ? "viewer"
      : value !== null && typeof value === "object" && typeof value.operation === "string"
        ? "writer" : "unknown";
    const isWriter = source === "writer";
    const isViewer = source === "viewer";
    const hasRevision = value?.trackerUpdatedAt != null;
    const trackerRevision = hasRevision ? normalizedTimestamp(value.trackerUpdatedAt) : undefined;
    const valid = value !== null && typeof value === "object" && !Array.isArray(value) &&
      value.version === 1 &&
      (isWriter || isViewer) &&
      validProject(value.project) &&
      typeof value.beadId === "string" && identity.test(value.beadId) &&
      typeof value.status === "string" && value.status.length > 0 &&
      normalizedTimestamp(value.at) !== undefined &&
      (!hasRevision || trackerRevision !== undefined) &&
      (!isViewer || !Object.hasOwn(value, "outdated") ||
        value.outdated === null || typeof value.outdated === "boolean") &&
      ["issueType", "trackerRevisionId", ...sharedFields.slice(2)]
        .every(key => validOptionalClaim(value, key));
    if (!valid) {
      report.coverageGaps.push({ source, line: lineNumber, reason: "unsupported-or-invalid-row" });
      continue;
    }
    rows.push({ ...value, source, line: lineNumber, trackerRevision });
  }
  return rows;
}

function revisionKey(row) {
  if (row.trackerRevisionId) return JSON.stringify([
    row.project, row.beadId, "writer-id", row.trackerRevisionId, row.trackerRevision,
  ]);
  return row.trackerRevision === undefined
    ? undefined
    : JSON.stringify([row.project, row.beadId, row.trackerRevision]);
}

function unpairedRecord(row, source, reason) {
  return {
    source, line: row.line, project: row.project, beadId: row.beadId,
    trackerUpdatedAt: row.trackerUpdatedAt ?? null, reason,
  };
}

function viewerProjectionGap(row, report) {
  const fields = viewerOnlyFields.filter(field => Object.hasOwn(row, field));
  if (fields.length) {
    report.coverageGaps.push({
      source: "viewer", line: row.line, project: row.project, beadId: row.beadId,
      reason: "no-writer-projection", fields,
    });
  }
}

function compare(writer, viewer) {
  const differences = [];
  const comparedFields = [];
  const unavailableFields = [];
  const historicalFields = viewer.outdated === true
    ? activityFields.filter(field => Object.hasOwn(writer, field) || Object.hasOwn(viewer, field))
    : [];
  for (const field of [...trackerFields, ...(viewer.outdated === true ? [] : activityFields)]) {
    const writerHas = Object.hasOwn(writer, field) && writer[field] !== null;
    const viewerHas = Object.hasOwn(viewer, field) && viewer[field] !== null;
    if (!writerHas || !viewerHas) {
      if (writerHas !== viewerHas) unavailableFields.push(field);
      continue;
    }
    comparedFields.push(field);
    if (writer[field] !== viewer[field]) {
      differences.push({ field, writer: writer[field], viewer: viewer[field] });
    }
  }
  return { differences, comparedFields, unavailableFields, historicalFields };
}

function replay(text) {
  const report = { version: 1, matches: [], mismatches: [], unpaired: [], coverageGaps: [] };
  const rows = readRows(text, report);
  const writers = rows.filter(row => row.source === "writer");
  const viewers = rows.filter(row => row.source === "viewer");
  const writerByRevision = new Map();
  const viewerByRevision = new Map();

  for (const [rows, index] of [[writers, writerByRevision], [viewers, viewerByRevision]]) {
    for (const row of rows) {
      const key = revisionKey(row);
      if (key === undefined) continue;
      const group = index.get(key) ?? [];
      group.push(row);
      index.set(key, group);
    }
  }
  for (const row of viewers) viewerProjectionGap(row, report);

  for (const writer of writers) {
    const key = revisionKey(writer);
    if (key === undefined) {
      report.unpaired.push(unpairedRecord(writer, "writer", "missing-tracker-revision"));
      continue;
    }
    const writerGroup = writerByRevision.get(key);
    const viewerGroup = viewerByRevision.get(key) ?? [];
    if (writerGroup.length !== 1) {
      report.unpaired.push(unpairedRecord(writer, "writer", "ambiguous-writer-revision"));
      continue;
    }
    if (!viewerGroup.length) {
      report.unpaired.push(unpairedRecord(writer, "writer", "writer-without-viewer"));
      continue;
    }
    for (const viewer of viewerGroup) {
      const result = compare(writer, viewer);
      const record = {
        project: writer.project, beadId: writer.beadId,
        trackerUpdatedAt: writer.trackerUpdatedAt ?? null,
        ...(writer.trackerRevisionId && { trackerRevisionId: writer.trackerRevisionId }),
        viewerTrackerUpdatedAt: viewer.trackerUpdatedAt ?? null,
        writerLine: writer.line, writerOperation: writer.operation, viewerLine: viewer.line,
        comparedFields: result.comparedFields,
        ...(result.unavailableFields.length && { unavailableFields: result.unavailableFields }),
        ...(result.historicalFields.length && { historicalFields: result.historicalFields }),
      };
      if (result.unavailableFields.length) {
        report.coverageGaps.push({
          source: "pair", writerLine: writer.line, viewerLine: viewer.line,
          project: writer.project, beadId: writer.beadId,
          reason: "shared-fields-unavailable", fields: result.unavailableFields,
        });
      }
      if (result.historicalFields.length) {
        report.coverageGaps.push({
          source: "viewer", line: viewer.line, project: viewer.project, beadId: viewer.beadId,
          reason: "historical-non-tracker-claims", fields: result.historicalFields,
        });
      }
      if (result.differences.length) report.mismatches.push({ ...record, differences: result.differences });
      else report.matches.push(record);
    }
  }
  for (const viewer of viewers) {
    const key = revisionKey(viewer);
    if (key === undefined) {
      report.unpaired.push(unpairedRecord(viewer, "viewer", "missing-tracker-revision"));
    } else if (!writerByRevision.has(key)) {
      report.unpaired.push(unpairedRecord(viewer, "viewer", "viewer-without-writer"));
    } else if (writerByRevision.get(key).length !== 1) {
      report.unpaired.push(unpairedRecord(viewer, "viewer", "ambiguous-writer-revision"));
    }
  }
  report.notes = [
    "RFC3339 trackerUpdatedAt values are paired by exact UTC instant without subsecond rounding.",
    "Opt-in writer revision identifiers distinguish guarded mutations with the same tracker timestamp.",
    "trackerUpdatedAt is an imperfect revision heuristic, not a guaranteed mutation identifier.",
    "A match compares shared tracker claims only; it does not establish matching execution.",
    "Viewer-only display, execution, presence, marker, and outdated activity claims have no writer projection here.",
  ];
  return report;
}

async function main() {
  const [inputPath, ...extra] = process.argv.slice(2);
  if (!inputPath || extra.length) {
    console.error("usage: node tools/audit-replay.mjs MIXED.jsonl");
    process.exitCode = 2;
    return;
  }
  try {
    const text = await readFile(inputPath, "utf8");
    process.stdout.write(`${JSON.stringify(replay(text), null, 2)}\n`);
  } catch (error) { // no-excuse-ok: catch
    if (error instanceof Error) {
      console.error(`audit-replay: ${error.message}`);
      process.exitCode = 1;
      return;
    }
    throw error;
  }
}

if (process.argv[1] && import.meta.url === pathToFileURL(path.resolve(process.argv[1])).href) {
  await main();
}
