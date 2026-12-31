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
import { Textarea } from "@/components/ui/textarea";
import type { Subject, SubjectInput } from "@/lib/types";

type SubjectDialogProps = {
  open: boolean;
  subject?: Subject | null;
  onOpenChange: (open: boolean) => void;
  onSubmit: (input: SubjectInput) => Promise<void>;
};

const emptyForm: SubjectInput = { name: "", semester: "", notes: "" };

export function SubjectDialog({
  open,
  subject,
  onOpenChange,
  onSubmit,
}: SubjectDialogProps) {
  const [form, setForm] = useState<SubjectInput>(emptyForm);
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setError(null);
    setForm(
      subject
        ? { name: subject.name, semester: subject.semester, notes: subject.notes }
        : emptyForm,
    );
  }, [open, subject]);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    setSaving(true);
    setError(null);
    try {
      await onSubmit(form);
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
            <DialogTitle>{subject ? "Izmeni predmet" : "Novi predmet"}</DialogTitle>
            <DialogDescription>
              Predmet, semestar i beleške ostaju sačuvani na disku.
            </DialogDescription>
          </DialogHeader>
          <div className="grid gap-2">
            <Label htmlFor="subject-name">Naziv</Label>
            <Input
              id="subject-name"
              value={form.name}
              onChange={(event) => setForm({ ...form, name: event.target.value })}
              required
            />
          </div>
          <div className="grid gap-2">
            <Label htmlFor="subject-semester">Semestar</Label>
            <Input
              id="subject-semester"
              value={form.semester}
              onChange={(event) =>
                setForm({ ...form, semester: event.target.value })
              }
              placeholder="npr. 3 ili 2026/27 zimski"
            />
          </div>
          <div className="grid gap-2">
            <Label htmlFor="subject-notes">Beleške</Label>
            <Textarea
              id="subject-notes"
              value={form.notes}
              onChange={(event) => setForm({ ...form, notes: event.target.value })}
            />
          </div>
          {error ? <p className="text-sm text-destructive">{error}</p> : null}
          <DialogFooter>
            <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
              Otkaži
            </Button>
            <Button type="submit" disabled={saving}>
              {saving ? "Čuvanje..." : "Sačuvaj"}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
