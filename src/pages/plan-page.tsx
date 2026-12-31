import { useEffect, useMemo, useState } from "react";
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
  generateStudyPlan,
  getDailyBudget,
  getStudyPlan,
  listSubjects,
  setDailyBudget,
  setStudyBlockDone,
} from "@/lib/api";
import { formatLongDate, relativeDayLabel } from "@/lib/dates";
import { examKindLabel, studyBlockKindLabel } from "@/lib/labels";
import { routeByPath } from "@/lib/navigation";
import type { StudyBlock, StudyPlan, Subject } from "@/lib/types";
import { useUiStore } from "@/stores/ui-store";

export function PlanPage() {
  const route = routeByPath("/plan");
  const selectedSubjectId = useUiStore((state) => state.selectedSubjectId);
  const setSelectedSubjectId = useUiStore((state) => state.setSelectedSubjectId);
  const [subjects, setSubjects] = useState<Subject[]>([]);
  const [plan, setPlan] = useState<StudyPlan | null>(null);
  const [budget, setBudget] = useState("3");
  const [loading, setLoading] = useState(true);
  const [savingBudget, setSavingBudget] = useState(false);
  const [generating, setGenerating] = useState(false);
  const [error, setError] = useState<string | null>(null);

  async function loadPlan(subjectId: number) {
    const nextPlan = await getStudyPlan(subjectId);
    setPlan(nextPlan);
    setBudget(String(nextPlan.dailyBudget));
  }

  useEffect(() => {
    Promise.all([listSubjects(), getDailyBudget()])
      .then(async ([nextSubjects, nextBudget]) => {
        setSubjects(nextSubjects);
        setBudget(String(nextBudget));
        const nextId =
          selectedSubjectId &&
          nextSubjects.some((subject) => subject.id === selectedSubjectId)
            ? selectedSubjectId
            : (nextSubjects[0]?.id ?? null);
        setSelectedSubjectId(nextId);
        if (nextId) {
          await loadPlan(nextId);
        }
      })
      .catch((err) => setError(errorMessage(err)))
      .finally(() => setLoading(false));
    // Load once on mount.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const groupedBlocks = useMemo(() => {
    const groups = new Map<string, StudyBlock[]>();
    for (const block of plan?.blocks ?? []) {
      const current = groups.get(block.day) ?? [];
      current.push(block);
      groups.set(block.day, current);
    }
    return [...groups.entries()];
  }, [plan]);

  async function handleSubjectChange(value: string) {
    const subjectId = Number(value);
    setSelectedSubjectId(subjectId);
    setError(null);
    try {
      await loadPlan(subjectId);
    } catch (err) {
      setError(errorMessage(err));
    }
  }

  async function handleSaveBudget() {
    setSavingBudget(true);
    setError(null);
    try {
      const nextBudget = await setDailyBudget(Number(budget));
      setBudget(String(nextBudget));
      if (selectedSubjectId) {
        await loadPlan(selectedSubjectId);
      }
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setSavingBudget(false);
    }
  }

  async function handleGenerate() {
    if (!selectedSubjectId) return;
    setGenerating(true);
    setError(null);
    try {
      const nextPlan = await generateStudyPlan(selectedSubjectId);
      setPlan(nextPlan);
    } catch (err) {
      setError(errorMessage(err));
    } finally {
      setGenerating(false);
    }
  }

  async function handleToggle(block: StudyBlock) {
    setError(null);
    try {
      await setStudyBlockDone(block.id, !block.done);
      if (selectedSubjectId) {
        await loadPlan(selectedSubjectId);
      }
    } catch (err) {
      setError(errorMessage(err));
    }
  }

  if (loading) {
    return (
      <section className="flex flex-1 flex-col gap-6 p-6">
        <PageHeader title={route.title} description={route.description} />
        <p className="text-sm text-muted-foreground">Učitavanje plana...</p>
      </section>
    );
  }

  return (
    <section className="flex flex-1 flex-col gap-6 p-6">
      <PageHeader
        title={route.title}
        description={route.description}
        actions={
          <Button
            disabled={!selectedSubjectId || generating}
            onClick={() => {
              void handleGenerate();
            }}
          >
            {generating ? "Računanje..." : plan?.blocks.length ? "Preračunaj plan" : "Napravi plan"}
          </Button>
        }
      />

      {error ? <StatusBanner message={error} /> : null}

      {subjects.length === 0 && !error ? (
        <div className="flex flex-1 flex-col items-start justify-center gap-3 rounded-xl border border-dashed border-border bg-muted/30 px-6 py-12">
          <h2 className="text-lg font-medium">Prvo unesi predmet i rok</h2>
          <p className="max-w-xl text-sm leading-6 text-muted-foreground">
            Plan nastaje iz tema, datuma ispita i dnevnog budžeta sati. AI ga ne računa.
          </p>
          <Button asChild>
            <Link to="/predmeti">Otvori predmete</Link>
          </Button>
        </div>
      ) : (
        <div className="flex flex-col gap-6">
          <div className="grid gap-4 md:grid-cols-[minmax(0,1fr)_220px_auto] md:items-end">
            <div className="grid gap-2">
              <Label>Predmet</Label>
              <Select
                value={selectedSubjectId ? String(selectedSubjectId) : undefined}
                onValueChange={(value) => {
                  void handleSubjectChange(value);
                }}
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
              <Label htmlFor="daily-budget">Dnevni budžet (sati)</Label>
              <Input
                id="daily-budget"
                type="number"
                min="0.5"
                max="16"
                step="0.5"
                value={budget}
                onChange={(event) => setBudget(event.target.value)}
              />
            </div>
            <Button
              variant="outline"
              disabled={savingBudget}
              onClick={() => {
                void handleSaveBudget();
              }}
            >
              {savingBudget ? "Čuvanje..." : "Sačuvaj budžet"}
            </Button>
          </div>

          {plan?.exam ? (
            <p className="text-sm text-muted-foreground">
              Plan ide do: {plan.exam.title} · {examKindLabel[plan.exam.kind]} ·{" "}
              {formatLongDate(plan.exam.examDate)}
            </p>
          ) : (
            <p className="text-sm text-muted-foreground">
              Za ovaj predmet nema predstojećeg roka. Dodaj ga u kalendar.
            </p>
          )}

          {plan?.warning ? <StatusBanner message={plan.warning} /> : null}

          {plan && plan.blocks.length === 0 ? (
            <div className="rounded-xl border border-dashed border-border bg-muted/30 px-6 py-12">
              <h2 className="text-lg font-medium">{route.emptyTitle}</h2>
              <p className="mt-2 max-w-xl text-sm leading-6 text-muted-foreground">
                {route.emptyDescription}
              </p>
            </div>
          ) : (
            <div className="flex flex-col gap-6">
              {groupedBlocks.map(([day, blocks]) => (
                <div key={day} className="flex flex-col gap-3">
                  <h2 className="text-sm font-medium">
                    {formatLongDate(day)} · {relativeDayLabel(day)}
                  </h2>
                  <ul className="divide-y rounded-xl border">
                    {blocks.map((block) => (
                      <li
                        key={block.id}
                        className="flex flex-col gap-3 px-4 py-3 sm:flex-row sm:items-center sm:justify-between"
                      >
                        <div className="min-w-0">
                          <div className="flex flex-wrap items-center gap-2">
                            <p className="truncate text-sm font-medium">
                              {block.topicTitle ?? studyBlockKindLabel[block.kind]}
                            </p>
                            <Badge variant="outline">
                              {studyBlockKindLabel[block.kind]}
                            </Badge>
                          </div>
                          <p className="text-xs text-muted-foreground">
                            {block.durationHours} h
                            {block.done ? " · urađeno" : ""}
                          </p>
                        </div>
                        <Button
                          variant={block.done ? "outline" : "secondary"}
                          onClick={() => {
                            void handleToggle(block);
                          }}
                        >
                          {block.done ? "Vrati" : "Urađeno"}
                        </Button>
                      </li>
                    ))}
                  </ul>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </section>
  );
}
