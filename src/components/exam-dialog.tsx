import { useEffect, useState, type FormEvent } from "react";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/components/ui/select";
import { Textarea } from "@/components/ui/textarea";
import { todayIso } from "@/lib/dates";
import { examKindLabel, examKinds } from "@/lib/labels";
import type { Exam, ExamInput, ExamKind, Subject } from "@/lib/types";

type ExamDialogProps = {
  open: boolean;
  exam?: Exam | null;
  subjects: Subject[];
  defaultSubjectId?: number | null;
  onOpenChange: (open: boolean) => void;
  onSubmit: (input: ExamInput) => Promise<void>;
};

export function ExamDialog({
  open,
  exam,
  subjects,
  defaultSubjectId,
  onOpenChange,
  onSubmit,
}: ExamDialogProps) {
  const [subjectId, setSubjectId] = useState("");
  const [title, setTitle] = useState("");
  const [kind, setKind] = useState<ExamKind>("ispit");
  const [examDate, setExamDate] = useState(todayIso());
  const [notes, setNotes] = useState("");
  const [reminderDays, setReminderDays] = useState("3");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setError(null);
    setSubjectId(
      String(exam?.subjectId ?? defaultSubjectId ?? subjects[0]?.id ?? ""),
    );
    setTitle(exam?.title ?? "");
    setKind(exam?.kind ?? "ispit");
    setExamDate(exam?.examDate ?? todayIso());
    setNotes(exam?.notes ?? "");
    setReminderDays(String(exam?.reminderDays ?? 3));
  }, [open, exam, defaultSubjectId, subjects]);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    setSaving(true);
    setError(null);
    try {
      await onSubmit({
        subjectId: Number(subjectId),
        title,
        kind,
        examDate,
        notes,
        reminderDays: Number(reminderDays),
      });
      onOpenChange(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setSaving(false);
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <form onSubmit={handleSubmit} className="grid gap-4">
          <DialogHeader>
            <DialogTitle>{exam ? "Izmeni događaj" : "Novi događaj"}</DialogTitle>
            <DialogDescription>
              Ispit, kolokvijum, projekat ili rok. Podsetnik je Windows notifikacija.
            </DialogDescription>
          </DialogHeader>
          <div className="grid gap-2">
            <Label>Predmet</Label>
            <Select value={subjectId} onValueChange={setSubjectId}>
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
            <Label htmlFor="exam-title">Naziv</Label>
            <Input
              id="exam-title"
              value={title}
              onChange={(event) => setTitle(event.target.value)}
              required
            />
          </div>
          <div className="grid gap-2">
            <Label>Vrsta</Label>
            <Select value={kind} onValueChange={(value) => setKind(value as ExamKind)}>
              <SelectTrigger className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {examKinds.map((item) => (
                  <SelectItem key={item} value={item}>
                    {examKindLabel[item]}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>
          <div className="grid gap-2">
            <Label htmlFor="exam-date">Datum</Label>
            <Input
              id="exam-date"
              type="date"
              value={examDate}
              onChange={(event) => setExamDate(event.target.value)}
              required
            />
          </div>
          <div className="grid gap-2">
            <Label htmlFor="exam-reminder">Podsetnik (dana ranije)</Label>
            <Input
              id="exam-reminder"
              type="number"
              min="0"
              max="30"
              value={reminderDays}
              onChange={(event) => setReminderDays(event.target.value)}
              required
            />
          </div>
          <div className="grid gap-2">
            <Label htmlFor="exam-notes">Beleške</Label>
            <Textarea
              id="exam-notes"
              value={notes}
              onChange={(event) => setNotes(event.target.value)}
            />
          </div>
          {error ? <p className="text-sm text-destructive">{error}</p> : null}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
              Otkaži
            </Button>
            <Button type="submit" disabled={saving || !subjectId}>
              {saving ? "Čuvanje..." : "Sačuvaj"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
