import {
  isPermissionGranted,
  requestPermission,
  sendNotification,
} from "@tauri-apps/plugin-notification";
import { listDueReminders, markRemindersSent } from "@/lib/api";
import { examKindLabel } from "@/lib/labels";
import type { ReminderItem } from "@/lib/types";

function reminderBody(item: ReminderItem): string {
  const kind = examKindLabel[item.kind];
  if (item.daysUntil === 0) {
    return `${kind} iz predmeta ${item.subjectName} je danas.`;
  }
  if (item.daysUntil === 1) {
    return `${kind} iz predmeta ${item.subjectName} je sutra.`;
  }
  return `${kind} iz predmeta ${item.subjectName} je za ${item.daysUntil} dana.`;
}

export async function notifyDueReminders(): Promise<void> {
  const due = await listDueReminders();
  if (due.length === 0) return;

  let granted = await isPermissionGranted();
  if (!granted) {
    granted = (await requestPermission()) === "granted";
  }
  if (!granted) return;

  for (const item of due) {
    sendNotification({
      title: item.title,
      body: reminderBody(item),
    });
  }

  await markRemindersSent(due.map((item) => item.examId));
}
