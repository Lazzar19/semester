import { useEffect, useMemo, useRef, useState } from "react";
import { Link } from "react-router-dom";
import { PageHeader } from "@/components/page-header";
import { StatusBanner } from "@/components/status-banner";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  errorMessage,
  getStudyStats,
  getTimerSettings,
  getTimerSnapshot,
  listSubjects,
  listTopics,
  pauseTimer,
  resumeTimer,
  setTimerSettings,
  startFocusSession,
  stopTimer,
} from "@/lib/api";
import {
  formatClock,
  formatSessionStamp,
  formatStudyDuration,
} from "@/lib/dates";
import { timerPhaseLabel } from "@/lib/labels";
import { routeByPath } from "@/lib/navigation";
import type {
  StudyStats,
  Subject,
  TimerSettings,
  TimerSnapshot,
  Topic,
} from "@/lib/types";
import { useUiStore } from "@/stores/ui-store";

function remainingFromSnapshot(
  snapshot: TimerSnapshot,
  fetchedAt: number,
  now: number,
): number {
  if (snapshot.status !== "running") return snapshot.remainingSeconds;
  const drifted = Math.floor((now - fetchedAt) / 1000);
  return Math.max(0, snapshot.remainingSeconds - drifted);
}

export function TimerPage() {
  const route = routeByPath("/tajmer");
  const selectedSubjectId = useUiStore((state) => state.selectedSubjectId);
  const setSelectedSubjectId = useUiStore((state) => state.setSelectedSubjectId);
  const snapshot = useUiStore((state) => state.timerSnapshot);
  const setTimerSnapshot = useUiStore((state) => state.setTimerSnapshot);
  const [subjects, setSubjects] = useState<Subject[]>([]);
  const [topics, setTopics] = useState<Topic[]>([]);
  const [topicId, setTopicId] = useState<number | null>(null);
  const [settings, setSettings] = useState<TimerSettings>({
    focusMinutes: 25,
    breakMinutes: 5,
  });
  const [focusInput, setFocusInput] = useState("25");
  const [breakInput, setBreakInput] = useState("5");
  const [stats, setStats] = useState<StudyStats | null>(null);
  const [loading, setLoading] = useState(true);
  const [savingSettings, setSavingSettings] = useState(false);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [now, setNow] = useState(() => Date.now());
  const fetchedAt = useRef(Date.now());

  const idle = snapshot?.phase === "idle" || snapshot === null;
  const running = snapshot?.status === "running";
  const paused = snapshot?.status === "paused";

  async function refreshTimer() {
    const [nextSnapshot, nextStats] = await Promise.all([
      getTimerSnapshot(),
      getStudyStats(),
    ]);
    fetchedAt.current = Date.now();
    setTimerSnapshot(nextSnapshot);
    setStats(nextStats);
    setNow(Date.now());
    return nextSnapshot;
  }

  async function loadTopics(subjectId: number, preferredTopicId?: number | null) {
    const nextTopics = await listTopics(subjectId);
    setTopics(nextTopics);
    const nextTopicId =
      preferredTopicId && nextTopics.some((topic) => topic.id === preferredTopicId)
        ? preferredTopicId
        : (nextTopics[0]?.id ?? null);
    setTopicId(nextTopicId);
  }

  useEffect(() => {
    Promise.all([listSubjects(), getTimerSettings(), getTimerSnapshot(), getStudyStats()])
      .then(async ([nextSubjects, nextSettings, nextSnapshot, nextStats]) => {
        setSubjects(nextSubjects);
        setSettings(nextSettings);
        setFocusInput(String(nextSettings.focusMinutes));
        setBreakInput(String(nextSettings.breakMinutes));
        fetchedAt.current = Date.now();
        setTimerSnapshot(nextSnapshot);
        setStats(nextStats);

        const nextSubjectId =
          nextSnapshot.subjectId ??
          (selectedSubjectId &&
          nextSubjects.some((subject) => subject.id === selectedSubjectId)
            ? selectedSubjectId
            : (nextSubjects[0]?.id ?? null));
        setSelectedSubjectId(nextSubjectId);
        if (nextSubjectId) {
          await loadTopics(nextSubjectId, nextSnapshot.topicId);
        }
      })
      .catch((err) => setError(errorMessage(err)))
      .finally(() => setLoading(false));
    // Load once on mount.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    if (!running) return;
    const tick = window.setInterval(() => {
      setNow(Date.now());
    }, 250);
    const poll = window.setInterval(() => {
      refreshTimer().catch((err) => setError(errorMessage(err)));
    }, 1000);
    const onVisible = () => {
      if (document.visibilityState === "visible") {
        refreshTimer().catch((err) => setError(errorMessage(err)));
      }
    };
    document.addEventListener("visibilitychange", onVisible);
    return () => {
      window.clearInterval(tick);
      window.clearInterval(poll);
      document.removeEventListener("visibilitychange", onVisible);
    };
    // Poll while the persisted timer is running.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [running]);

  const remaining = snapshot
    ? remainingFromSnapshot(snapshot, fetchedAt.current, now)
    : settings.focusMinutes * 60;

  useEffect(() => {
    if (!running || remaining > 0) return;
    refreshTimer().catch((err) => setError(errorMessage(err)));
    // Refresh as soon as the local clock reaches zero.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [remaining, running]);

  const selectedSubject = useMemo(
    () => subjects.find((subject) => subject.id === selectedSubjectId) ?? null,
    [subjects, selectedSubjectId],
  );
  const selectedTopic = useMemo(
    () => topics.find((topic) => topic.id === topicId) ?? null,
    [topics, topicId],
  );
  const activeSubjectName =
    subjects.find((subject) => subject.id === snapshot?.subjectId)?.name ??
    selectedSubject?.name ??
    null;
  const activeTopicTitle =
    topics.find((topic) => topic.id === snapshot?.topicId)?.title ??
    selectedTopic?.title ??
    null;

  async function handleSubjectChange(value: string) {
    const subjectId = Number(value);
    setSelectedSubjectId(subjectId);
    setError(null);
    try {
      await loadTopics(subjectId);
    } catch (err) {
      setError(errorMessage(err));
    }
  }

  async function handleSaveSettings() {
    setSavingSettings(true);
    setError(null);
    try {
      const next = await setTimerSettings({
        focusMinutes: Number(focusInput),
        breakMinutes: Number(breakInput),
      });
      setSettings(next);
      setFocusInput(String(next.focusMinutes));
      setBreakInput(String(next.breakMinutes));
      await refreshTimer();
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setSavingSettings(false);
    }
  }

  async function runAction(action: () => Promise<TimerSnapshot>) {
    setBusy(true);
    setError(null);
    try {
      const next = await action();
      fetchedAt.current = Date.now();
      setTimerSnapshot(next);
      setNow(Date.now());
      setStats(await getStudyStats());
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setBusy(false);
    }
  }

  if (loading) {
    return (
      <section className="flex flex-1 flex-col gap-6 p-6">
        <PageHeader title={route.title} description={route.description} />
        <p className="text-sm text-muted-foreground">Učitavanje tajmera...</p>
      </section>
    );
  }

  return (
    <section className="flex flex-1 flex-col gap-6 p-6">
      <PageHeader title={route.title} description={route.description} />

      {error ? <StatusBanner message={error} /> : null}

      {subjects.length === 0 && !error ? (
        <div className="flex flex-1 flex-col items-start justify-center gap-3 rounded-xl border border-dashed border-border bg-muted/30 px-6 py-12">
          <h2 className="text-lg font-medium">Prvo unesi predmet i temu</h2>
          <p className="max-w-xl text-sm leading-6 text-muted-foreground">
            Sesija se veže za predmet i temu. Trajanje se računa iz sata, pa rad u
            pozadini i restart ne kvare merenje.
          </p>
          <Button asChild>
            <Link to="/predmeti">Otvori predmete</Link>
          </Button>
        </div>
      ) : (
        <div className="grid gap-6 lg:grid-cols-[minmax(0,1.2fr)_minmax(0,1fr)]">
          <div className="flex flex-col gap-6">
            <div className="flex flex-col gap-4 rounded-xl border p-5">
              <div className="flex flex-wrap items-center gap-2">
                <Badge variant="outline">
                  {timerPhaseLabel[snapshot?.phase ?? "idle"]}
                </Badge>
                {paused ? <Badge variant="secondary">Pauzirano</Badge> : null}
                {activeSubjectName ? (
                  <p className="text-sm text-muted-foreground">
                    {activeSubjectName}
                    {activeTopicTitle ? ` · ${activeTopicTitle}` : ""}
                  </p>
                ) : null}
              </div>

              <p className="font-medium tracking-tight text-6xl tabular-nums">
                {formatClock(remaining)}
              </p>
              <p className="text-sm text-muted-foreground">
                {snapshot?.phase === "break"
                  ? `Pauza traje ${snapshot.breakMinutes} min.`
                  : `Fokus traje ${snapshot?.focusMinutes ?? settings.focusMinutes} min.`}
              </p>

              <div className="grid gap-4 md:grid-cols-2">
                <div className="grid gap-2">
                  <Label>Predmet</Label>
                  <Select
                    value={selectedSubjectId ? String(selectedSubjectId) : undefined}
                    onValueChange={(value) => {
                      void handleSubjectChange(value);
                    }}
                    disabled={!idle}
                  >
                    <SelectTrigger className="w-full">
                      <SelectValue placeholder="Izaberi predmet" />
                    </SelectTrigger>
                    <SelectContent>
                      {subjects.map((subject) => (
                        <SelectItem key={subject.id} value={String(subject.id)}>
                          {subject.name}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                </div>
                <div className="grid gap-2">
                  <Label>Tema</Label>
                  <Select
                    value={topicId ? String(topicId) : undefined}
                    onValueChange={(value) => setTopicId(Number(value))}
                    disabled={!idle || topics.length === 0}
                  >
                    <SelectTrigger className="w-full">
                      <SelectValue placeholder="Izaberi temu" />
                    </SelectTrigger>
                    <SelectContent>
                      {topics.map((topic) => (
                        <SelectItem key={topic.id} value={String(topic.id)}>
                          {topic.title}
                        </SelectItem>
                      ))}
                    </SelectContent>
                  </Select>
                </div>
              </div>

              {idle && topics.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                  Za ovaj predmet nema tema. Dodaj temu pre pokretanja sesije.
                </p>
              ) : null}

              <div className="flex flex-wrap gap-2">
                {idle ? (
                  <Button
                    disabled={busy || !selectedSubjectId || !topicId}
                    onClick={() => {
                      if (!selectedSubjectId || !topicId) return;
                      void runAction(() =>
                        startFocusSession(selectedSubjectId, topicId),
                      );
                    }}
                  >
                    Pokreni fokus
                  </Button>
                ) : null}
                {running ? (
                  <Button
                    variant="outline"
                    disabled={busy}
                    onClick={() => {
                      void runAction(pauseTimer);
                    }}
                  >
                    Pauziraj
                  </Button>
                ) : null}
                {paused ? (
                  <Button
                    disabled={busy}
                    onClick={() => {
                      void runAction(resumeTimer);
                    }}
                  >
                    Nastavi
                  </Button>
                ) : null}
                {!idle ? (
                  <Button
                    variant="secondary"
                    disabled={busy}
                    onClick={() => {
                      void runAction(stopTimer);
                    }}
                  >
                    Zaustavi
                  </Button>
                ) : null}
              </div>
            </div>

            <div className="grid gap-4 rounded-xl border p-5 md:grid-cols-[1fr_1fr_auto] md:items-end">
              <div className="grid gap-2">
                <Label htmlFor="focus-minutes">Fokus (minuti)</Label>
                <Input
                  id="focus-minutes"
                  type="number"
                  min="1"
                  max="180"
                  value={focusInput}
                  disabled={!idle}
                  onChange={(event) => setFocusInput(event.target.value)}
                />
              </div>
              <div className="grid gap-2">
                <Label htmlFor="break-minutes">Pauza (minuti)</Label>
                <Input
                  id="break-minutes"
                  type="number"
                  min="1"
                  max="60"
                  value={breakInput}
                  disabled={!idle}
                  onChange={(event) => setBreakInput(event.target.value)}
                />
              </div>
              <Button
                variant="outline"
                disabled={!idle || savingSettings}
                onClick={() => {
                  void handleSaveSettings();
                }}
              >
                {savingSettings ? "Čuvanje..." : "Sačuvaj trajanje"}
              </Button>
            </div>
          </div>

          <div className="flex flex-col gap-4">
            <div className="grid gap-3 sm:grid-cols-3 lg:grid-cols-1">
              <div className="rounded-xl border p-4">
                <p className="text-sm text-muted-foreground">Danas</p>
                <p className="mt-1 text-lg font-medium">
                  {formatStudyDuration(stats?.todayFocusSeconds ?? 0)}
                </p>
              </div>
              <div className="rounded-xl border p-4">
                <p className="text-sm text-muted-foreground">Poslednjih 7 dana</p>
                <p className="mt-1 text-lg font-medium">
                  {formatStudyDuration(stats?.weekFocusSeconds ?? 0)}
                </p>
              </div>
              <div className="rounded-xl border p-4">
                <p className="text-sm text-muted-foreground">Završene sesije</p>
                <p className="mt-1 text-lg font-medium">{stats?.sessionCount ?? 0}</p>
              </div>
            </div>

            <div className="flex flex-col gap-3 rounded-xl border p-4">
              <h2 className="text-sm font-medium">Po predmetu</h2>
              {stats && stats.bySubject.length > 0 ? (
                <ul className="flex flex-col gap-2">
                  {stats.bySubject.map((item) => (
                    <li
                      key={item.subjectId}
                      className="flex items-center justify-between gap-3 text-sm"
                    >
                      <span>{item.subjectName}</span>
                      <span className="text-muted-foreground">
                        {formatStudyDuration(item.focusSeconds)} · {item.sessionCount}
                      </span>
                    </li>
                  ))}
                </ul>
              ) : (
                <p className="text-sm text-muted-foreground">
                  Još nema završenih sesija.
                </p>
              )}
            </div>

            <div className="flex flex-col gap-3 rounded-xl border p-4">
              <h2 className="text-sm font-medium">Nedavne sesije</h2>
              {stats && stats.recentSessions.length > 0 ? (
                <ul className="divide-y">
                  {stats.recentSessions.map((session) => (
                    <li key={session.id} className="flex flex-col gap-1 py-2 first:pt-0 last:pb-0">
                      <p className="text-sm font-medium">
                        {session.topicTitle ?? session.subjectName}
                      </p>
                      <p className="text-xs text-muted-foreground">
                        {session.subjectName} · {formatStudyDuration(session.durationSeconds)} ·{" "}
                        {formatSessionStamp(session.startedAt)}
                      </p>
                    </li>
                  ))}
                </ul>
              ) : (
                <p className="text-sm text-muted-foreground">
                  Pokreni fokus da bi se sesija sačuvala.
                </p>
              )}
            </div>
          </div>
        </div>
      )}
    </section>
  );
}
