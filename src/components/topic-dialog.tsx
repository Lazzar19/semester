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
import { topicStatusLabel, topicStatuses } from "@/lib/labels";
import type { Topic, TopicInput, TopicStatus } from "@/lib/types";

type TopicDialogProps = {
  open: boolean;
  subjectId: number;
  topic?: Topic | null;
  onOpenChange: (open: boolean) => void;
  onSubmit: (input: TopicInput) => Promise<void>;
};

export function TopicDialog({
  open,
  subjectId,
  topic,
  onOpenChange,
  onSubmit,
}: TopicDialogProps) {
  const [title, setTitle] = useState("");
  const [hours, setHours] = useState("2");
  const [status, setStatus] = useState<TopicStatus>("nije_poceto");
  const [saving, setSaving] = useState(false);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    if (!open) return;
    setError(null);
    setTitle(topic?.title ?? "");
    setHours(topic ? String(topic.estimatedHours) : "2");
    setStatus(topic?.status ?? "nije_poceto");
  }, [open, topic]);

  async function handleSubmit(event: FormEvent) {
    event.preventDefault();
    setSaving(true);
    setError(null);
    try {
      await onSubmit({
        subjectId,
        title,
        estimatedHours: Number(hours),
        status,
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
            <DialogTitle>{topic ? "Izmeni temu" : "Nova tema"}</DialogTitle>
            <DialogDescription>
              Tema ili poglavlje, sa procenom obima u satima.
            </DialogDescription>
          </DialogHeader>
          <div className="grid gap-2">
            <Label htmlFor="topic-title">Naziv</Label>
            <Input
              id="topic-title"
              value={title}
              onChange={(event) => setTitle(event.target.value)}
              required
            />
          </div>
          <div className="grid gap-2">
            <Label htmlFor="topic-hours">Procena obima (sati)</Label>
            <Input
              id="topic-hours"
              type="number"
              min="0.5"
              step="0.5"
              value={hours}
              onChange={(event) => setHours(event.target.value)}
              required
            />
          </div>
          <div className="grid gap-2">
            <Label>Status</Label>
            <Select
              value={status}
              onValueChange={(value) => setStatus(value as TopicStatus)}
            >
              <SelectTrigger className="w-full">
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {topicStatuses.map((item) => (
                  <SelectItem key={item} value={item}>
                    {topicStatusLabel[item]}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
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
