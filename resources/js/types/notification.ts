/** As src/models/notification_settings.rs `SettingsProps` serializes it. The secret itself never leaves the server. */
export type NotificationSettings = {
  provider: string;
  enabled: boolean;
  url: string;
  has_authorization: boolean;
};
