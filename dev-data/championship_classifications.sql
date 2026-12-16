--
-- PostgreSQL database dump
--

\restrict vnudJqW9LSVgiT6H3Ru1vFJGuD9x0mpUw8ZZHqYM6HHJEAXtmV8eOcngK8ZQs2W

-- Dumped from database version 17.11 (Debian 17.11-1.pgdg13+2)
-- Dumped by pg_dump version 17.11 (Debian 17.11-1.pgdg13+2)

SET statement_timeout = 0;
SET lock_timeout = 0;
SET idle_in_transaction_session_timeout = 0;
SET transaction_timeout = 0;
SET client_encoding = 'UTF8';
SET standard_conforming_strings = on;
SELECT pg_catalog.set_config('search_path', '', false);
SET check_function_bodies = false;
SET xmloption = content;
SET client_min_messages = warning;
SET row_security = off;

--
-- Data for Name: championship_classifications; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.championship_classifications (championship_id, division, journee, updated_at, teams) VALUES ('dacf3cbf-7122-43c1-85bb-8949e71878b7', 'D1', 7, '2026-11-08 16:00:47.174859+00', '[{"form": ["win", "win", "win", "win", "win", "win"], "stats": {"diff": 18, "wins": 6, "draws": 0, "losses": 0, "points": 18, "matches": 6, "win_rate": 100.0, "points_for": 74, "points_against": 56}, "status": "qualified", "team_id": "38c14d11-aa95-4f48-aff9-c2a2422669e1", "position": 1}, {"form": ["win", "win", "win", "win", "win", "loss"], "stats": {"diff": 10, "wins": 5, "draws": 0, "losses": 1, "points": 15, "matches": 6, "win_rate": 83.3, "points_for": 70, "points_against": 60}, "status": "qualified", "team_id": "26ca4463-9326-4167-b245-d0b13b991ae0", "position": 2}, {"form": ["win", "win", "win", "win", "loss", "loss"], "stats": {"diff": 2, "wins": 4, "draws": 0, "losses": 2, "points": 12, "matches": 6, "win_rate": 66.7, "points_for": 66, "points_against": 64}, "status": "barrage", "team_id": "5dd5a382-2320-432f-b642-7843ba63bfd1", "position": 3}, {"form": ["win", "win", "win", "loss", "loss", "loss"], "stats": {"diff": -6, "wins": 3, "draws": 0, "losses": 3, "points": 9, "matches": 6, "win_rate": 50.0, "points_for": 62, "points_against": 68}, "status": "safe", "team_id": "4fb9bb03-002b-4b56-ab55-e0f1776186d2", "position": 4}, {"form": ["win", "win", "loss", "loss", "loss", "loss"], "stats": {"diff": -14, "wins": 2, "draws": 0, "losses": 4, "points": 6, "matches": 6, "win_rate": 33.3, "points_for": 58, "points_against": 72}, "status": "safe", "team_id": "fa5ddaff-3f77-4b34-b485-9e21cb22c13c", "position": 5}, {"form": ["win", "loss", "loss", "loss", "loss", "loss"], "stats": {"diff": -22, "wins": 1, "draws": 0, "losses": 5, "points": 3, "matches": 6, "win_rate": 16.7, "points_for": 54, "points_against": 76}, "status": "relegated", "team_id": "545ff5f3-7dd6-40ad-9416-1115b4cfa9d4", "position": 6}]');
INSERT INTO public.championship_classifications (championship_id, division, journee, updated_at, teams) VALUES ('dacf3cbf-7122-43c1-85bb-8949e71878b7', 'D2', 7, '2026-11-08 16:00:47.176646+00', '[{"form": ["win", "win", "win", "win", "win", "win"], "stats": {"diff": 18, "wins": 6, "draws": 0, "losses": 0, "points": 18, "matches": 6, "win_rate": 100.0, "points_for": 74, "points_against": 56}, "status": "qualified", "team_id": "8b9a4990-0814-44fb-8c56-10f0201f0de6", "position": 1}, {"form": ["win", "win", "win", "win", "win", "loss"], "stats": {"diff": 10, "wins": 5, "draws": 0, "losses": 1, "points": 15, "matches": 6, "win_rate": 83.3, "points_for": 70, "points_against": 60}, "status": "qualified", "team_id": "47fbab79-1e19-485e-bef5-872fc833a7e3", "position": 2}, {"form": ["win", "win", "win", "win", "loss", "loss"], "stats": {"diff": 2, "wins": 4, "draws": 0, "losses": 2, "points": 12, "matches": 6, "win_rate": 66.7, "points_for": 66, "points_against": 64}, "status": "barrage", "team_id": "905d0494-d668-4c7f-a7bf-1065660da743", "position": 3}, {"form": ["win", "win", "win", "loss", "loss", "loss"], "stats": {"diff": -6, "wins": 3, "draws": 0, "losses": 3, "points": 9, "matches": 6, "win_rate": 50.0, "points_for": 62, "points_against": 68}, "status": "safe", "team_id": "e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb", "position": 4}, {"form": ["win", "win", "loss", "loss", "loss", "loss"], "stats": {"diff": -14, "wins": 2, "draws": 0, "losses": 4, "points": 6, "matches": 6, "win_rate": 33.3, "points_for": 58, "points_against": 72}, "status": "safe", "team_id": "31c4957a-3cc3-4e60-9d37-5a8235e86772", "position": 5}, {"form": ["win", "loss", "loss", "loss", "loss", "loss"], "stats": {"diff": -22, "wins": 1, "draws": 0, "losses": 5, "points": 3, "matches": 6, "win_rate": 16.7, "points_for": 54, "points_against": 76}, "status": "relegated", "team_id": "35f6a35f-3630-4fac-a771-10066938373c", "position": 6}]');
INSERT INTO public.championship_classifications (championship_id, division, journee, updated_at, teams) VALUES ('dacf3cbf-7122-43c1-85bb-8949e71878b7', 'D3', 7, '2026-11-08 16:00:47.177884+00', '[{"form": ["win", "win", "win", "win", "win", "win"], "stats": {"diff": 18, "wins": 6, "draws": 0, "losses": 0, "points": 18, "matches": 6, "win_rate": 100.0, "points_for": 74, "points_against": 56}, "status": "qualified", "team_id": "b976e92a-9473-4f7e-b102-f81a2d869714", "position": 1}, {"form": ["win", "win", "win", "win", "win", "loss"], "stats": {"diff": 10, "wins": 5, "draws": 0, "losses": 1, "points": 15, "matches": 6, "win_rate": 83.3, "points_for": 70, "points_against": 60}, "status": "qualified", "team_id": "caee29a6-c1af-4d74-8197-402f7654633d", "position": 2}, {"form": ["win", "win", "win", "win", "loss", "loss"], "stats": {"diff": 2, "wins": 4, "draws": 0, "losses": 2, "points": 12, "matches": 6, "win_rate": 66.7, "points_for": 66, "points_against": 64}, "status": "barrage", "team_id": "05867f0a-8049-42f8-8c4f-f4d43f7c7094", "position": 3}, {"form": ["win", "win", "win", "loss", "loss", "loss"], "stats": {"diff": -6, "wins": 3, "draws": 0, "losses": 3, "points": 9, "matches": 6, "win_rate": 50.0, "points_for": 62, "points_against": 68}, "status": "safe", "team_id": "926259b6-de06-4fd6-ab9b-5146b49d2edd", "position": 4}, {"form": ["win", "win", "loss", "loss", "loss", "loss"], "stats": {"diff": -14, "wins": 2, "draws": 0, "losses": 4, "points": 6, "matches": 6, "win_rate": 33.3, "points_for": 58, "points_against": 72}, "status": "safe", "team_id": "bcbcdcaa-08f1-4158-b94e-a2411141ab13", "position": 5}, {"form": ["win", "loss", "loss", "loss", "loss", "loss"], "stats": {"diff": -22, "wins": 1, "draws": 0, "losses": 5, "points": 3, "matches": 6, "win_rate": 16.7, "points_for": 54, "points_against": 76}, "status": "relegated", "team_id": "6b13369e-9fdb-43d5-8808-f811bfb51055", "position": 6}]');


--
-- PostgreSQL database dump complete
--

\unrestrict vnudJqW9LSVgiT6H3Ru1vFJGuD9x0mpUw8ZZHqYM6HHJEAXtmV8eOcngK8ZQs2W

