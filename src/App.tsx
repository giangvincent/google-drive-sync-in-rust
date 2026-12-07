import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

function formatBytes(bytes: number | null | undefined) {
  if (bytes == null) return "n/a";
  const units = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  let v = bytes;
  while (v >= 1024 && i < units.length - 1) { v /= 1024; i++; }
  return `${v.toFixed(2)} ${units[i]}`;
}

export default function App() {
  const [status, setStatus] = useState<any>(null);
  const [logs, setLogs] = useState<string[]>([]);
  const [progress, setProgress] = useState("");
  const [backupRoot, setBackupRoot] = useState("");
  const [driveRoot, setDriveRoot] = useState("");
  const [clientId, setClientId] = useState("");
  const [clientSecret, setClientSecret] = useState("");
  const [excludeText, setExcludeText] = useState("");
  const [honorGitignore, setHonorGitignore] = useState(true);
  const [prereq, setPrereq] = useState<any>(null);

  const refresh = async () => {
    try {
      const s = await invoke("get_status");
      setStatus(s);
    } catch (e) { console.error(e); }
  };

  useEffect(() => {
    invoke("check_prereqs").then(setPrereq).catch(console.error);
    (async () => {
      try {
        const s: any = await invoke("get_status");
        setStatus(s);
        if (s?.backup_root) setBackupRoot(s.backup_root);
        if (s?.drive_backup_root) setDriveRoot(s.drive_backup_root);
        if (s?.exclude_patterns) setExcludeText((s.exclude_patterns as string[]).join("\n"));
        if (typeof s?.honor_gitignore === "boolean") setHonorGitignore(s.honor_gitignore);
      } catch (e) { console.error(e); }
    })();
    const un = listen("rclone-progress", (e) => {
      const msg = String(e.payload);
      setLogs((l) => [...l, msg]);
      if (/Transferred:\s*[\d.]+\s*\w+\s*\/\s*[\d.]+\s*\w+,\s*\d+%/.test(msg)) {
        setProgress(msg.trim());
      }
    });
    return () => { un.then((f) => f()); };
  }, []);

  const call = async (name: string, args?: any) => {
    setLogs((l) => [...l, `> ${name}`]);
    try {
      const r = await invoke(name, args);
      setLogs((l) => [...l, `${name} ok: ${JSON.stringify(r)}`]);
      await refresh();
    } catch (e) {
      const msg = String(e);
      setLogs((l) => [...l, `${name} FAILED: ${msg}`]);
      alert(msg);
    }
  };

  return (
    <div style={{ padding: 16, fontFamily: "sans-serif" }}>
      <h1>Google Drive Backup</h1>
      <p>Git repository contents are not backed up.</p>

      <section>
        <h2>Prerequisites</h2>
        <button onClick={() => invoke("check_prereqs").then(setPrereq)}>Recheck rclone</button>
        {prereq && (
          <p>{prereq.available ? `rclone ${prereq.version || ""}` : prereq.guidance}</p>
        )}
      </section>

      <section>
        <h2>Backup Root</h2>
        <input value={backupRoot} onChange={(e) => setBackupRoot(e.target.value)} placeholder="/path/to/folder" />
        <button onClick={() => call("set_backup_root", { path: backupRoot })}>Set</button>
        <button onClick={() => call("scan_backup_root")}>Scan</button>
      </section>

      <section>
        <h2>Drive Backup Root</h2>
        <input value={driveRoot} onChange={(e) => setDriveRoot(e.target.value)} placeholder="Backups/machine" />
        <button onClick={() => call("set_drive_backup_root", { path: driveRoot })}>Set</button>
      </section>

      <section>
        <h2>Auth</h2>
        <p>
          Status: {status?.auth_ready ? "Authenticated" : status?.has_credentials ? "Credentials saved — click Authenticate" : "No credentials"}
        </p>
        <input value={clientId} onChange={(e) => setClientId(e.target.value)} placeholder="client_id" />
        <input type="password" value={clientSecret} onChange={(e) => setClientSecret(e.target.value)} placeholder="client_secret" />
        <button onClick={() => call("save_auth_config", { clientId, clientSecret })}>Save</button>
        <button onClick={() => call("authenticate")}>Authenticate</button>
        <button onClick={() => call("sign_out")}>Sign out</button>

        <details style={{ marginTop: 8 }}>
          <summary>Google Cloud setup (one-time)</summary>
          <ol>
            <li>Open Google Cloud Console → APIs &amp; Services → Credentials.</li>
            <li>Create an OAuth client ID. Recommended type: <strong>Desktop app</strong> (no redirect URI registration needed).</li>
            <li>If you use type <strong>Web application</strong> instead, add <code>http://127.0.0.1:53682/</code> under "Authorized redirect URIs".</li>
            <li>Set the project publishing status to <strong>Personal mode</strong> (single owner) to avoid the "unverified app" block and 7-day token expiry. Avoid Testing mode unless you need multi-account testing.</li>
            <li>This app requests the <code>drive.file</code> scope (only files it creates), which is non-sensitive and needs no verification. Do not change it to <code>drive</code> unless you must read pre-existing files.</li>
            <li>Copy the Client ID and Client Secret above, then click Save.</li>
            <li>Click Authenticate; a browser window opens — complete sign-in.</li>
          </ol>
          <button onClick={() => window.open("https://console.cloud.google.com/apis/credentials", "_blank")}>
            Open Google Cloud Console
          </button>
        </details>
      </section>

      <section>
        <h2>Exclusions</h2>
        <p>Ignore patterns (gitignore syntax), one per line. Applies to files and folders. Defaults always applied.</p>
        <label>
          <input type="checkbox" checked={honorGitignore} onChange={(e) => { setHonorGitignore(e.target.checked); call("set_honor_gitignore", { honor: e.target.checked }); }} />
          Honor .gitignore / .ignore files in folders
        </label>
        <textarea value={excludeText} onChange={(e) => setExcludeText(e.target.value)} rows={4} style={{ width: "100%" }} />
        <button onClick={() => call("set_exclude_patterns", { patterns: excludeText.split("\n").map((s) => s.trim()).filter(Boolean) })}>Save Exclusions</button>
      </section>
      <section>
        <h2>Status</h2>
        {status && (
          <div>
            <p><strong>State:</strong> {Object.keys(status.operation_state || {})[0] || "idle"}</p>
            <p><strong>Backup Root:</strong> {status.backup_root || "-"}</p>
            <p><strong>Drive Backup Root:</strong> {status.drive_backup_root}</p>
            {status.scan && (
              <div>
                <p><strong>Eligible files:</strong> {status.scan.eligible_count}</p>
                <p><strong>Eligible bytes:</strong> {formatBytes(status.scan.eligible_bytes)}</p>
                <p><strong>Skipped repo folders:</strong> {status.scan.skipped_repo_folders}</p>
                <p><strong>Skipped symlinks:</strong> {status.scan.skipped_symlinks}</p>
                {status.scan.warnings?.length > 0 && <p><strong>Warnings:</strong> {status.scan.warnings.length}</p>}
              </div>
            )}
            {status.last_run && (
              <div>
                <p><strong>Last run:</strong> transferred {status.last_run.transferred}, skipped {status.last_run.skipped}, errors {status.last_run.errors}</p>
              </div>
            )}
          </div>
        )}
        {(() => {
          const st = Object.keys(status?.operation_state || {})[0] || "idle";
          const scanReady = st === "scan_ready";
          const running = st === "running";
          const paused = st === "paused";
          return (
            <>
              <button disabled={!scanReady} onClick={() => call("preview_sync")}>Preview Sync</button>
              <button disabled={!scanReady} onClick={() => call("start_sync")}>Start Sync</button>
              <button disabled={!running} onClick={() => call("pause_sync")}>Pause</button>
              <button disabled={!paused} onClick={() => call("resume_sync")}>Resume</button>
              <p>Current state: {st}</p>
            </>
          );
        })()}
      </section>

      <section>
        <h2>Logs</h2>
        {progress && <p style={{ margin: "4px 0", fontWeight: "bold" }}>{progress}</p>}
        <pre style={{ maxHeight: 200, overflow: "auto" }}>{logs.join("\n")}</pre>
      </section>
    </div>
  );
}