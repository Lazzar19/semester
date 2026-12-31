import { useEffect, useMemo, useState } from "react";
import { Pencil, Plus, Trash2 } from "lucide-react";
import { ConfirmDelete } from "@/components/confirm-delete";
import { EmptyScreen } from "@/components/empty-screen";
import { PageHeader } from "@/components/page-header";
import { StatusBanner } from "@/components/status-banner";
import { SubjectDialog } from "@/components/subject-dialog";
import { TopicDialog } from "@/components/topic-dialog";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  createSubject,
  createTopic,
  deleteSubject,
  deleteTopic,
  errorMessage,
  listSubjects,
  listTopics,
  updateSubject,
  updateTopic,
} from "@/lib/api";
import { topicStatusLabel } from "@/lib/labels";
import { routeByPath } from "@/lib/navigation";
import type { Subject, SubjectInput, Topic, TopicInput } from "@/lib/types";
import { useUiStore } from "@/stores/ui-store";

export function SubjectsPage() {
  const route = routeByPath("/predmeti");
  const selectedSubjectId = useUiStore((state) => state.selectedSubjectId);
  const setSelectedSubjectId = useUiStore((state) => state.setSelectedSubjectId);
  const [subjects, setSubjects] = useState<Subject[]>([]);
  const [topics, setTopics] = useState<Topic[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [subjectDialogOpen, setSubjectDialogOpen] = useState(false);
  const [editingSubject, setEditingSubject] = useState<Subject | null>(null);
  const [topicDialogOpen, setTopicDialogOpen] = useState(false);
  const [editingTopic, setEditingTopic] = useState<Topic | null>(null);
  const [deleteSubjectOpen, setDeleteSubjectOpen] = useState(false);
  const [topicToDelete, setTopicToDelete] = useState<Topic | null>(null);

  const selectedSubject = useMemo(
    () => subjects.find((subject) => subject.id === selectedSubjectId) ?? null,
    [subjects, selectedSubjectId],
  );

  async function refresh(preferredId?: number | null) {
    const nextSubjects = await listSubjects();
    setSubjects(nextSubjects);
    const nextId =
      preferredId && nextSubjects.some((subject) => subject.id === preferredId)
        ? preferredId
        : (nextSubjects[0]?.id ?? null);
    setSelectedSubjectId(nextId);
    setTopics(nextId ? await listTopics(nextId) : []);
  }

  useEffect(() => {
    refresh(selectedSubjectId)
      .catch((err) => setError(errorMessage(err)))
      .finally(() => setLoading(false));
    // Load once on mount; later refreshes are explicit after mutations.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  useEffect(() => {
    if (!selectedSubjectId) {
      setTopics([]);
      return;
    }
    listTopics(selectedSubjectId)
      .then(setTopics)
      .catch((err) => setError(errorMessage(err)));
  }, [selectedSubjectId]);

  async function handleSaveSubject(input: SubjectInput) {
    const saved = editingSubject
      ? await updateSubject(editingSubject.id, input)
      : await createSubject(input);
    await refresh(saved.id);
  }

  async function handleSaveTopic(input: TopicInput) {
    if (editingTopic) {
      await updateTopic(editingTopic.id, input);
    } else {
      await createTopic(input);
    }
    if (selectedSubjectId) {
      setTopics(await listTopics(selectedSubjectId));
    }
  }

  async function handleDeleteSubject() {
    if (!selectedSubject) return;
    await deleteSubject(selectedSubject.id);
    setDeleteSubjectOpen(false);
    await refresh(null);
  }

  async function handleDeleteTopic() {
    if (!topicToDelete) return;
    await deleteTopic(topicToDelete.id);
    setTopicToDelete(null);
    if (selectedSubjectId) {
      setTopics(await listTopics(selectedSubjectId));
    }
  }

  const addSubjectButton = (
    <Button
      onClick={() => {
        setEditingSubject(null);
        setSubjectDialogOpen(true);
      }}
    >
      <Plus />
      Novi predmet
    </Button>
  );

  if (loading) {
    return (
      <section className="flex flex-1 flex-col gap-6 p-6">
        <PageHeader title={route.title} description={route.description} />
        <p className="text-sm text-muted-foreground">Učitavanje predmeta...</p>
      </section>
    );
  }

  if (subjects.length === 0 && !error) {
    return (
      <>
        <div className="flex justify-end px-6 pt-6">{addSubjectButton}</div>
        <EmptyScreen route={route} />
        <SubjectDialog
          open={subjectDialogOpen}
          subject={editingSubject}
          onOpenChange={setSubjectDialogOpen}
          onSubmit={handleSaveSubject}
        />
      </>
    );
  }

  return (
    <section className="flex flex-1 flex-col gap-6 p-6">
      <PageHeader
        title={route.title}
        description={route.description}
        actions={addSubjectButton}
      />

      {error ? <StatusBanner message={error} /> : null}

      {subjects.length === 0 ? null : (
        <div className="grid gap-6 lg:grid-cols-[240px_minmax(0,1fr)]">
          <div className="flex flex-col gap-1">
            {subjects.map((subject) => {
              const active = subject.id === selectedSubjectId;
              return (
                <button
                  key={subject.id}
                  type="button"
                  onClick={() => setSelectedSubjectId(subject.id)}
                  className={`rounded-lg px-3 py-2 text-left transition-colors ${
                    active
                      ? "bg-muted text-foreground"
                      : "text-muted-foreground hover:bg-muted/60 hover:text-foreground"
                  }`}
                >
                  <span className="block truncate text-sm font-medium">
                    {subject.name}
                  </span>
                  <span className="block truncate text-xs">
                    {subject.semester || "Bez semestra"}
                  </span>
                </button>
              );
            })}
          </div>

          {selectedSubject ? (
            <div className="flex flex-col gap-6">
              <div className="flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
                <div className="flex flex-col gap-1">
                  <h2 className="text-lg font-medium">{selectedSubject.name}</h2>
                  <p className="text-sm text-muted-foreground">
                    {selectedSubject.semester || "Semestar nije unet"}
                  </p>
                  {selectedSubject.notes ? (
                    <p className="max-w-2xl text-sm leading-6">{selectedSubject.notes}</p>
                  ) : null}
                </div>
                <div className="flex gap-2">
                  <Button
                    variant="outline"
                    onClick={() => {
                      setEditingSubject(selectedSubject);
                      setSubjectDialogOpen(true);
                    }}
                  >
                    <Pencil />
                    Izmeni
                  </Button>
                  <Button
                    variant="destructive"
                    onClick={() => setDeleteSubjectOpen(true)}
                  >
                    <Trash2 />
                    Obriši
                  </Button>
                </div>
              </div>

              <div className="flex items-center justify-between gap-3">
                <h3 className="text-sm font-medium">Teme</h3>
                <Button
                  variant="outline"
                  onClick={() => {
                    setEditingTopic(null);
                    setTopicDialogOpen(true);
                  }}
                >
                  <Plus />
                  Nova tema
                </Button>
              </div>

              {topics.length === 0 ? (
                <p className="rounded-xl border border-dashed border-border bg-muted/30 px-4 py-8 text-sm text-muted-foreground">
                  Još nema tema za ovaj predmet. Dodaj poglavlja koja će kasnije ući u plan učenja.
                </p>
              ) : (
                <ul className="divide-y rounded-xl border">
                  {topics.map((topic) => (
                    <li
                      key={topic.id}
                      className="flex flex-col gap-3 px-4 py-3 sm:flex-row sm:items-center sm:justify-between"
                    >
                      <div className="min-w-0">
                        <p className="truncate text-sm font-medium">{topic.title}</p>
                        <p className="text-xs text-muted-foreground">
                          {topic.estimatedHours} h
                        </p>
                      </div>
                      <div className="flex items-center gap-2">
                        <Badge variant="secondary">
                          {topicStatusLabel[topic.status]}
                        </Badge>
                        <Button
                          variant="ghost"
                          size="icon-sm"
                          onClick={() => {
                            setEditingTopic(topic);
                            setTopicDialogOpen(true);
                          }}
                        >
                          <Pencil />
                          <span className="sr-only">Izmeni temu</span>
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon-sm"
                          onClick={() => setTopicToDelete(topic)}
                        >
                          <Trash2 />
                          <span className="sr-only">Obriši temu</span>
                        </Button>
                      </div>
                    </li>
                  ))}
                </ul>
              )}
            </div>
          ) : null}
        </div>
      )}

      <SubjectDialog
        open={subjectDialogOpen}
        subject={editingSubject}
        onOpenChange={setSubjectDialogOpen}
        onSubmit={handleSaveSubject}
      />
      {selectedSubject ? (
        <TopicDialog
          open={topicDialogOpen}
          subjectId={selectedSubject.id}
          topic={editingTopic}
          onOpenChange={setTopicDialogOpen}
          onSubmit={handleSaveTopic}
        />
      ) : null}
      <ConfirmDelete
        open={deleteSubjectOpen}
        title="Obrisati predmet?"
        description="Brisanjem predmeta brišu se i njegove teme i događaji iz kalendara."
        onOpenChange={setDeleteSubjectOpen}
        onConfirm={() => {
          handleDeleteSubject().catch((err) => setError(errorMessage(err)));
        }}
      />
      <ConfirmDelete
        open={topicToDelete !== null}
        title="Obrisati temu?"
        description="Tema će biti uklonjena iz predmeta."
        onOpenChange={(open) => {
          if (!open) setTopicToDelete(null);
        }}
        onConfirm={() => {
          handleDeleteTopic().catch((err) => setError(errorMessage(err)));
        }}
      />
    </section>
  );
}
