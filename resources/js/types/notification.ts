/** As src/models/notification_settings.rs `SettingsProps` serializes it. The secret itself never leaves the server. */
export type NotificationSettings = {
  provider: string;
  enabled: boolean;
  url: string;
  has_authorization: boolean;
  /** Whether reminders carry the "Open" and "Complete" actions. */
  actions_enabled: boolean;
  daily_reminder: {
    enabled: boolean;
    /** Like `07:45`, in `time_zone`. */
    time: string;
    /** An IANA name, `null` until the reminder is first turned on. */
    time_zone: string | null;
  };
};
