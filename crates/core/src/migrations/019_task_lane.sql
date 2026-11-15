-- Migration 19: which conversation a message of a session belongs to, and what the user marked it
-- as. `lane`: `single` (one agent for every app), `app:<id>` (an app's agent), `coordinator` (a
-- crew's plan and answer), `plan` (the plan of work in phases); NULL: a task from before, or one
-- outside a session. A message goes on only with a conversation of its own lane. `intent`: `talk`
-- (the user marked the message as talk only: nothing is made), `review` (a message written while
-- a plan or a phase waits for the user's decision: it is answered, nothing is changed); NULL: the
-- agent tells talk from work itself. `phase`: a task's part in its session's work in phases, so
-- nothing has to guess it from the prompt or from where the project is: `plan:<project>` (a version
-- of the plan, or its questions), `phase:<project>:<n>:<run>` (a run of phase n) or
-- `talk:<project>` (talk while a decision waits); NULL: none. `template`: the prompt template the
-- message was sent with (its id): the prompt stays the user's own words, and what the template
-- adds is told to the agent when it runs.
ALTER TABLE tasks ADD COLUMN lane TEXT;
ALTER TABLE tasks ADD COLUMN intent TEXT;
ALTER TABLE tasks ADD COLUMN phase TEXT;
ALTER TABLE tasks ADD COLUMN template TEXT;
