-- Commands the user saves in Settings > Commands (spec/data-model.md: "commands",
-- "command_types").

-- Kind of command. Fixed list, stored as the user named them and never translated.
CREATE TABLE command_types (
    id   INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT    NOT NULL UNIQUE
);
INSERT INTO command_types (name) VALUES ('consola'), ('agente');

CREATE TABLE commands (
    id              INTEGER PRIMARY KEY AUTOINCREMENT,
    command_type_id INTEGER NOT NULL REFERENCES command_types (id),
    command         TEXT    NOT NULL
);
CREATE INDEX idx_commands_command_type_id ON commands (command_type_id);

-- Claude Code commands offered before in the terminal context menu.
INSERT INTO commands (command_type_id, command)
    SELECT id, '/usage' FROM command_types WHERE name = 'agente';
INSERT INTO commands (command_type_id, command)
    SELECT id, '/context' FROM command_types WHERE name = 'agente';
INSERT INTO commands (command_type_id, command)
    SELECT id, '/compact' FROM command_types WHERE name = 'agente';
INSERT INTO commands (command_type_id, command)
    SELECT id, '/status' FROM command_types WHERE name = 'agente';
