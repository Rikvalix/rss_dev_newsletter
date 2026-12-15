-- Add migration script here
ALTER TABLE ai_classification add column target_day DATE;
UPDATE ai_classification set target_day = DATE(created_at);
ALTER TABLE ai_classification alter column target_day set not null;

ALTER TABLE ai_summary add column target_day DATE;
UPDATE ai_summary set target_day = DATE(created_at);
ALTER TABLE ai_summary alter column target_day set not null;

ALTER TABLE summary add column target_day DATE;
UPDATE summary set target_day = DATE(created_at);
ALTER TABLE summary alter column target_day set not null;