-- Add migration script here
ALTER TABLE ai_classification add constraint ai_classification_uk_target_day unique (target_day);
ALTER TABLE ai_summary add constraint ai_summary_uk_unique_target_day unique (target_day);
ALTER TABLE summary add constraint summary_uk_unique_target_day unique (target_day);