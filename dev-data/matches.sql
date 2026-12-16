--
-- PostgreSQL database dump
--

\restrict 8TdfZkrHCFkccrsOwlDqFiTEyFbSZm2xDaJKAbK7JGeaJwXXcntLV2K9FQcb48m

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
-- Data for Name: matches; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.matches (id, competition_id, competition_type, journee, phase, round, team1_id, team2_id, team1_score, team2_score, winner, manches, best_of, current_manche, current_scores, status, verified, verified_by, verified_at, date, "time", location, duration, created_at, updated_at, started_at, ended_at) VALUES ('d2d01102-9337-4003-a092-b7c85d2d086d', 'dacf3cbf-7122-43c1-85bb-8949e71878b7', 'championship', 1, NULL, NULL, '05867f0a-8049-42f8-8c4f-f4d43f7c7094', '926259b6-de06-4fd6-ab9b-5146b49d2edd', 5, 3, '', '[{"team1": 5, "team2": 3, "number": 1}]', 13, 1, '{"team1": 5, "team2": 3, "manche": 1}', 'in_progress', false, NULL, NULL, '2026-11-08 20:00:00+00', NULL, 'Terrain clos de Beauvoir-sur-Niort', NULL, '2026-11-08 19:05:11.575599+00', '2026-11-08 19:05:11.660285+00', '2026-11-08 19:05:11.658488+00', NULL);
INSERT INTO public.matches (id, competition_id, competition_type, journee, phase, round, team1_id, team2_id, team1_score, team2_score, winner, manches, best_of, current_manche, current_scores, status, verified, verified_by, verified_at, date, "time", location, duration, created_at, updated_at, started_at, ended_at) VALUES ('0d7f0bad-29d7-430d-b4a3-5dd8410b2ad2', 'dacf3cbf-7122-43c1-85bb-8949e71878b7', 'championship', 1, NULL, NULL, '38c14d11-aa95-4f48-aff9-c2a2422669e1', '4fb9bb03-002b-4b56-ab55-e0f1776186d2', NULL, NULL, '', 'null', 13, 0, '{"team1": 0, "team2": 0, "manche": 0}', 'scheduled', false, NULL, NULL, '2026-11-08 14:00:00+00', NULL, 'Boulodrome de Niort', NULL, '2026-11-08 19:05:11.563672+00', '2026-11-08 19:05:11.563672+00', NULL, NULL);
INSERT INTO public.matches (id, competition_id, competition_type, journee, phase, round, team1_id, team2_id, team1_score, team2_score, winner, manches, best_of, current_manche, current_scores, status, verified, verified_by, verified_at, date, "time", location, duration, created_at, updated_at, started_at, ended_at) VALUES ('4dba59a5-fab7-4dd0-9537-9c46920e253f', 'dacf3cbf-7122-43c1-85bb-8949e71878b7', 'championship', 1, NULL, NULL, '26ca4463-9326-4167-b245-d0b13b991ae0', '5dd5a382-2320-432f-b642-7843ba63bfd1', 15, 11, '', '[{"team1": 6, "team2": 4, "number": 1}, {"team1": 9, "team2": 7, "number": 2}]', 13, 2, '{"team1": 15, "team2": 11, "manche": 2}', 'in_progress', false, NULL, NULL, '2026-11-08 15:00:00+00', NULL, 'Complexe sportif de Bressuire', NULL, '2026-11-08 19:05:11.566462+00', '2026-11-08 19:05:11.653717+00', '2026-11-08 19:05:11.650219+00', NULL);
INSERT INTO public.matches (id, competition_id, competition_type, journee, phase, round, team1_id, team2_id, team1_score, team2_score, winner, manches, best_of, current_manche, current_scores, status, verified, verified_by, verified_at, date, "time", location, duration, created_at, updated_at, started_at, ended_at) VALUES ('ade0392c-6537-4843-9f1f-0850fbdbb294', 'dacf3cbf-7122-43c1-85bb-8949e71878b7', 'championship', 1, NULL, NULL, 'e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb', '8b9a4990-0814-44fb-8c56-10f0201f0de6', NULL, NULL, '', 'null', 13, 0, '{"team1": 0, "team2": 0, "manche": 0}', 'scheduled', false, NULL, NULL, '2026-11-08 16:00:00+00', NULL, 'Boulodrome d''Airvault', NULL, '2026-11-08 19:05:11.572978+00', '2026-11-08 19:05:11.572978+00', NULL, NULL);
INSERT INTO public.matches (id, competition_id, competition_type, journee, phase, round, team1_id, team2_id, team1_score, team2_score, winner, manches, best_of, current_manche, current_scores, status, verified, verified_by, verified_at, date, "time", location, duration, created_at, updated_at, started_at, ended_at) VALUES ('0b549533-7e56-4cc9-b6de-1c82e40cdab4', 'dacf3cbf-7122-43c1-85bb-8949e71878b7', 'championship', 1, NULL, NULL, '905d0494-d668-4c7f-a7bf-1065660da743', '31c4957a-3cc3-4e60-9d37-5a8235e86772', NULL, NULL, '', 'null', 13, 0, '{"team1": 0, "team2": 0, "manche": 0}', 'scheduled', false, NULL, NULL, '2026-11-08 18:00:00+00', NULL, 'Salle des fêtes de Mauléon', NULL, '2026-11-08 19:05:11.573893+00', '2026-11-08 19:05:11.573893+00', NULL, NULL);
INSERT INTO public.matches (id, competition_id, competition_type, journee, phase, round, team1_id, team2_id, team1_score, team2_score, winner, manches, best_of, current_manche, current_scores, status, verified, verified_by, verified_at, date, "time", location, duration, created_at, updated_at, started_at, ended_at) VALUES ('938e8b01-2b7c-4bd2-ab37-df862c9ce4fb', 'dacf3cbf-7122-43c1-85bb-8949e71878b7', 'championship', 1, NULL, NULL, 'caee29a6-c1af-4d74-8197-402f7654633d', '6b13369e-9fdb-43d5-8808-f811bfb51055', NULL, NULL, '', 'null', 13, 0, '{"team1": 0, "team2": 0, "manche": 0}', 'scheduled', false, NULL, NULL, '2026-11-08 15:30:00+00', NULL, 'Boulodrome de Melle', NULL, '2026-11-08 19:05:11.574768+00', '2026-11-08 19:05:11.574768+00', NULL, NULL);


--
-- PostgreSQL database dump complete
--

\unrestrict 8TdfZkrHCFkccrsOwlDqFiTEyFbSZm2xDaJKAbK7JGeaJwXXcntLV2K9FQcb48m

