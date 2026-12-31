import { useEffect, useMemo, useState } from "react";
import { Link } from "react-router-dom";
import { Pencil, Plus, Trash2 } from "lucide-react";
import { ConfirmDelete } from "@/components/confirm-delete";
import { ExamDialog } from "@/components/exam-dialog";
import { PageHeader } from "@/components/page-header";
import { StatusBanner } from "@/components/status-banner";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import {
  createExam,
  deleteExam,
  errorMessage,
  listExams,
  listSubjects,
  updateExam,
} from "@/lib/api";
import { formatLongDate, relativeDayLabel, todayIso } from "@/lib/dates";
import { examKindLabel } from "@/lib/labels";
import { routeByPath } from "@/lib/navigation";
import type { Exam, ExamInput, Subject } from "@/lib/types";
import { useUiStore } from "@/stores/ui-store";

export function CalendarPage() {
  const route = routeByPath("/kalendar");
  const selectedSubjectId = useUiStore((state) => state.selectedSubjectId);
  const [subjects, setSubjects] = useState<Subject[]>([]);
  const [exams, setExams] = useState<Exam[]>([]);
  const [filter, setFilter] = useState("all");
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [dialogOpen, setDialogOpen] = useState(false);
  const [editingExam, setEditingExam] = useState<Exam | null>(null);
  const [examToDelete, setExamToDelete] = useState<Exam | null>(null);

  async function refresh() {
    const [nextSubjects, nextExams] = await Promise.all([
      listSubjects(),
      listExams(),
    ]);
    setSubjects(nextSubjects);
    setExams(nextExams);
  }

  useEffect(() => {
    refresh()
      .catch((err) => setError(errorMessage(err)))
      .finally(() => setLoading(false));
  }, []);

  const visibleExams = useMemo(() => {
    if (filter === "all") return exams;
    return exams.filter((exam) => String(exam.subjectId) === filter);
  }, [exams, filter]);

  const today = todayIso();
  const upcoming = visibleExams.filter((exam) => exam.examDate >= today);
  const past = visibleExams.filter((exam) => exam.examDate < today).reverse();

  async function handleSave(input: ExamInput) {
    if (editingExam) {
      await updateExam(editingExam.id, input);
    } else {
      await createExam(input);
    }
    await refresh();
  }

  async function handleDelete() {
    if (!examToDelete) return;
    await deleteExam(examToDelete.id);
    setExamToDelete(null);
    await refresh();
  }

  if (loading) {
    return (
      <section className="flex flex-1 flex-col gap-6 p-6">
        <PageHeader title={route.title} description={route.description} />
        <p className="text-sm text-muted-foreground">Učitavanje kalendara...</p>
      </section>
    );
  }

  return (
    <section className="flex flex-1 flex-col gap-6 p-6">
      <PageHeader
        title={route.title}
        description={route.description}
        actions={
          <>
            {subjects.length > 0 ? (
              <Select value={filter} onValueChange={setFilter}>
                <SelectTrigger>
                  <SelectValue placeholder="Svi predmeti" />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="all">Svi predmeti</SelectItem>
                  {subjects.map((subject) => (
                    <SelectItem key={subject.id} value={String(subject.id)}>
                      {subject.name}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            ) : null}
            <Button
              disabled={subjects.length === 0}
              onClick={() => {
                setEditingExam(null);
                setDialogOpen(true);
              }}
            >
              <Plus />
              Novi događaj
            </Button>
          </>
        }
      />

      {error ? <StatusBanner message={error} /> : null}

      {subjects.length === 0 && !error ? (
        <div className="flex flex-1 flex-col items-start justify-center gap-3 rounded-xl border border-dashed border-border bg-muted/30 px-6 py-12">
          <h2 className="text-lg font-medium">Prvo unesi predmet</h2>
          <p className="max-w-xl text-sm leading-6 text-muted-foreground">
            Kalendar vezuje ispite i rokove za predmet. Dodaj predmet, pa onda događaj.
          </p>
          <Button asChild>
            <Link to="/predmeti">Otvori predmete</Link>
          </Button>
        </div>
      ) : exams.length === 0 && !error ? (
        <div className="flex flex-1 flex-col items-start justify-center gap-3 rounded-xl border border-dashed border-border bg-muted/30 px-6 py-12">
          <h2 className="text-lg font-medium">{route.emptyTitle}</h2>
          <p className="max-w-xl text-sm leading-6 text-muted-foreground">
            {route.emptyDescription}
          </p>
        </div>
      ) : (
        <div className="flex flex-col gap-8">
          <ExamGroup
            title="Predstojeći"
            exams={upcoming}
            empty="Nema predstojećih događaja."
            onEdit={(exam) => {
              setEditingExam(exam);
              setDialogOpen(true);
            }}
            onDelete={setExamToDelete}
          />
          {past.length > 0 ? (
            <ExamGroup
              title="Prošli"
              exams={past}
              empty=""
              onEdit={(exam) => {
                setEditingExam(exam);
                setDialogOpen(true);
              }}
              onDelete={setExamToDelete}
            />
          ) : null}
        </div>
      )}

      <ExamDialog
        open={dialogOpen}
        exam={editingExam}
        subjects={subjects}
        defaultSubjectId={selectedSubjectId}
        onOpenChange={setDialogOpen}
        onSubmit={handleSave}
      />
      <ConfirmDelete
        open={examToDelete !== null}
        title="Obrisati događaj?"
        description="Događaj će biti uklonjen iz kalendara."
        onOpenChange={(open) => {
          if (!open) setExamToDelete(null);
        }}
        onConfirm={() => {
          handleDelete().catch((err) => setError(errorMessage(err)));
        }}
      />
    </section>
  );
}

type ExamGroupProps = {
  title: string;
  exams: Exam[];
  empty: string;
  onEdit: (exam: Exam) => void;
  onDelete: (exam: Exam) => void;
};

function ExamGroup({ title, exams, empty, onEdit, onDelete }: ExamGroupProps) {
  return (
    <div className="flex flex-col gap-3">
      <h2 className="text-sm font-medium">{title}</h2>
      {exams.length === 0 ? (
        <p className="text-sm text-muted-foreground">{empty}</p>
      ) : (
        <ul className="divide-y rounded-xl border">
          {exams.map((exam) => (
            <li
              key={exam.id}
              className="flex flex-col gap-3 px-4 py-3 sm:flex-row sm:items-center sm:justify-between"
            >
              <div className="min-w-0">
                <div className="flex flex-wrap items-center gap-2">
                  <p className="truncate text-sm font-medium">{exam.title}</p>
                  <Badge variant="outline">{examKindLabel[exam.kind]}</Badge>
                </div>
                <p className="text-xs text-muted-foreground">
                  {exam.subjectName} · {formatLongDate(exam.examDate)} ·{" "}
                  {relativeDayLabel(exam.examDate)}
                </p>
              </div>
              <div className="flex items-center gap-1">
                <Button variant="ghost" size="icon-sm" onClick={() => onEdit(exam)}>
                  <Pencil />
                  <span className="sr-only">Izmeni događaj</span>
                </Button>
                <Button
                  variant="ghost"
                  size="icon-sm"
                  onClick={() => onDelete(exam)}
                >
                  <Trash2 />
                  <span className="sr-only">Obriši događaj</span>
                </Button>
              </div>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
