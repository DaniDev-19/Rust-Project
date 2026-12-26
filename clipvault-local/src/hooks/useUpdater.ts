import { invoke } from "@tauri-apps/api/core";
import { relaunch } from "@tauri-apps/plugin-process";
import { check, type DownloadEvent, type Update } from "@tauri-apps/plugin-updater";
import { useEffect, useRef, useState } from "react";

type UpdatePhase =
  | "idle"
  | "checking"
  | "up-to-date"
  | "available"
  | "installing"
  | "unsupported"
  | "error";

export function useUpdater() {
  const updateRef = useRef<Update | null>(null);
  const [phase, setPhase] = useState<UpdatePhase>("idle");
  const [version, setVersion] = useState<string | null>(null);
  const [notes, setNotes] = useState("");
  const [progress, setProgress] = useState<number | null>(null);
  const [error, setError] = useState("");

  useEffect(
    () => () => {
      if (updateRef.current) void updateRef.current.close();
    },
    [],
  );

  async function checkForUpdates() {
    if (phase === "checking" || phase === "installing") return;

    setPhase("checking");
    setError("");
    setProgress(null);

    try {
      const isAppImage = await invoke<boolean>("is_appimage");
      if (!isAppImage) {
        setPhase("unsupported");
        return;
      }

      if (updateRef.current) {
        await updateRef.current.close();
        updateRef.current = null;
      }

      const update = await check({ timeout: 20_000 });
      if (!update) {
        setVersion(null);
        setNotes("");
        setPhase("up-to-date");
        return;
      }

      updateRef.current = update;
      setVersion(update.version);
      setNotes(update.body ?? "");
      setPhase("available");
    } catch (reason) {
      setError(String(reason));
      setPhase("error");
    }
  }

  async function installUpdate() {
    const update = updateRef.current;
    if (!update || phase === "installing") return;

    setPhase("installing");
    setError("");
    setProgress(0);
    let downloaded = 0;
    let contentLength: number | undefined;

    const onEvent = (event: DownloadEvent) => {
      if (event.event === "Started") {
        contentLength = event.data.contentLength;
      } else if (event.event === "Progress") {
        downloaded += event.data.chunkLength;
        if (contentLength && contentLength > 0) {
          setProgress(Math.min(100, Math.round((downloaded / contentLength) * 100)));
        }
      } else if (event.event === "Finished") {
        setProgress(100);
      }
    };

    try {
      await update.downloadAndInstall(onEvent);
      updateRef.current = null;
      await relaunch();
    } catch (reason) {
      setError(String(reason));
      setPhase("error");
    }
  }

  return {
    phase,
    version,
    notes,
    progress,
    error,
    checkForUpdates,
    installUpdate,
  };
}
