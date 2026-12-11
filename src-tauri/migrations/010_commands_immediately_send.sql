-- Whether a saved command is sent (Enter pressed) as soon as it is picked in the terminal
-- context menu, or only typed for the user to finish (spec/data-model.md: "commands").
ALTER TABLE commands ADD COLUMN immediately_send INTEGER NOT NULL DEFAULT 0;
