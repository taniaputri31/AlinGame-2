ALTER TABLE player_saves ADD COLUMN weather_tmp INTEGER NOT NULL DEFAULT 0;
UPDATE player_saves SET weather_tmp = current_weather;
ALTER TABLE player_saves DROP COLUMN current_weather;
ALTER TABLE player_saves ADD COLUMN current_weather INTEGER NOT NULL DEFAULT 0
    CHECK (current_weather BETWEEN 0 AND 3);
UPDATE player_saves SET current_weather = weather_tmp;
ALTER TABLE player_saves DROP COLUMN weather_tmp;