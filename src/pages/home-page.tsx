import { useEffect, useState } from "react";
import { Link } from "react-router-dom";
import { PageHeader } from "@/components/page-header";
import { StatusBanner } from "@/components/status-banner";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import { errorMessage, getDashboardSummary } from "@/lib/api";
import { formatLongDate, relativeDayLabel } from "@/lib/dates";
import { examKindLabel, studyBlockKindLabel } from "@/lib/labels";
import { routeByPath } from "@/lib/navigation";
import type { DashboardSummary } from "@/lib/types";

export function HomePage() {
  const route = routeByPath("/");
  const [summary, setSummary] = useState<DashboardSummary | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    getDashboardSummary()
      .then(setSummary)
      .catch((err) => setError(errorMessage(err)))
      .finally(() => setLoading(false));
  }, []);

  if (loading) {
    return (
      <section className="flex flex-1 flex-col gap-6 p-6">
        <PageHeader title={route.title} description="Najbliži rok i današnji plan." />
        <p className="text-sm text-muted-foreground">Učitavanje pregleda...</p>
      </section>
    );
  }

  const hasData =
    (summary?.subjectCount ?? 0) > 0 ||
    (summary?.upcomingExams.length ?? 0) > 0 ||
    (summary?.todayBlocks.length ?? 0) > 0;

  return (
    <section className="flex flex-1 flex-col gap-6 p-6">
      <PageHeader
        title={route.title}
        description="Najbliži rok i današnji plan."
        actions={
          <>
            <Button variant="outline" asChild>
              <Link to="/predmeti">Predmeti</Link>
            </Button>
            <Button variant="outline" asChild>
              <Link to="/kalendar">Kalendar</Link>
            </Button>
            <Button asChild>
              <Link to="/plan">Plan</Link>
            </Button>
          </>
        }
      />

      {error ? <StatusBanner message={error} /> : null}

      {!hasData && !error ? (
        <div className="flex flex-1 flex-col items-start justify-center gap-3 rounded-xl border border-dashed border-border bg-muted/30 px-6 py-12">
          <h2 className="text-lg font-medium">{route.emptyTitle}</h2>
          <p className="max-w-xl text-sm leading-6 text-muted-foreground">
            {route.emptyDescription}
          </p>
        </div>
      ) : summary ? (
        <div className="grid gap-6 lg:grid-cols-2">
          <div className="flex flex-col gap-3 rounded-xl border p-4">
            <h2 className="text-sm font-medium">Najbliži rok</h2>
            {summary.nearestExam ? (
              <div className="flex flex-col gap-2">
                <div className="flex flex-wrap items-center gap-2">
                  <p className="text-lg font-medium">{summary.nearestExam.title}</p>
                  <Badge variant="outline">
                    {examKindLabel[summary.nearestExam.kind]}
                  </Badge>
                </div>
                <p className="text-sm text-muted-foreground">
                  {summary.nearestExam.subjectName} ·{" "}
                  {formatLongDate(summary.nearestExam.examDate)}
                </p>
                <p className="text-sm">{relativeDayLabel(summary.nearestExam.examDate)}</p>
              </div>
            ) : (
              <p className="text-sm text-muted-foreground">
                Nema predstojećeg roka. Dodaj ispit ili kolokvijum u kalendar.
              </p>
            )}
          </div>

          <div className="flex flex-col gap-3 rounded-xl border p-4">
            <h2 className="text-sm font-medium">Današnji plan</h2>
            {summary.todayBlocks.length > 0 ? (
              <ul className="flex flex-col gap-2">
                {summary.todayBlocks.map((block) => (
                  <li key={block.id} className="text-sm">
                    <span className="font-medium">
                      {block.topicTitle ?? studyBlockKindLabel[block.kind]}
                    </span>
                    <span className="text-muted-foreground">
                      {" "}
                      · {block.subjectName} · {block.durationHours} h
                      {block.done ? " · urađeno" : ""}
                    </span>
                  </li>
                ))}
              </ul>
            ) : (
              <p className="text-sm leading-6 text-muted-foreground">
                Za danas nema blokova. Napravi plan učenja iz tema i datuma ispita.
              </p>
            )}
            <p className="text-sm text-muted-foreground">
              Predmeta: {summary.subjectCount} · Tema: {summary.topicCount}
            </p>
          </div>

          {summary.upcomingExams.length > 0 ? (
            <div className="flex flex-col gap-3 lg:col-span-2">
              <h2 className="text-sm font-medium">Sledeći događaji</h2>
              <ul className="divide-y rounded-xl border">
                {summary.upcomingExams.map((exam) => (
                  <li
                    key={exam.id}
                    className="flex flex-col gap-1 px-4 py-3 sm:flex-row sm:items-center sm:justify-between"
                  >
                    <div>
                      <p className="text-sm font-medium">{exam.title}</p>
                      <p className="text-xs text-muted-foreground">
                        {exam.subjectName} · {examKindLabel[exam.kind]}
                      </p>
                    </div>
                    <p className="text-sm text-muted-foreground">
                      {formatLongDate(exam.examDate)} · {relativeDayLabel(exam.examDate)}
                    </p>
                  </li>
                ))}
              </ul>
            </div>
          ) : null}
        </div>
      ) : null}
    </section>
  );
}
