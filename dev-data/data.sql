--
-- PostgreSQL database dump
--

\restrict EmOoCkdvppAODdcgCo9pzbbnN9GIceM9Pgt4oiFqd6lA3USjdxBPrdjTdVVAgrH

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
-- Data for Name: championships; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.championships (id, name, code, season, description, league, divisions, total_journees, journee_duration, classification_primary, classification_secondary, classification_tertiary, status, current_journee, current_phase, organizer_id, created_at, updated_at) VALUES ('dacf3cbf-7122-43c1-85bb-8949e71878b7', 'Championnat de Palet en Deux-Sèvres 2026-2027', 'CDSMR 79', '2026-2027', 'Championnat départemental de palet en Deux-Sèvres (79) organisé par le CDSMR 79, divisions D1 à D3. Matchs en 13 points.', 'Deux-Sèvres', '{D1,D2,D3}', 14, '15 jours', 'points', 'diff', 'points_for', 'in_progress', 1, NULL, '3fa85f64-5717-4562-b3fc-2c963f66afa6', '2026-11-08 16:00:47.118162+00', '2026-11-08 16:00:47.155214+00');


--
-- Data for Name: championship_classifications : DÉPLACÉ (issue #55)
-- Les matchs et classements sont insérés par le backend (seed_dev_data)
-- APRÈS les équipes (dev-data/matches.sql, championship_classifications.sql),
-- pour garantir la cohérence des clés étrangères (migration 0015).
-- Sur une base existante, la migration 0015 nettoie les orphelins.

--



--
-- Data for Name: championship_teams; Type: TABLE DATA; Schema: public; Owner: -
--



--
-- Data for Name: clubs; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('38c14d11-aa95-4f48-aff9-c2a2422669e1', 'Niort Palet Club', NULL, 'NIO', NULL, NULL, 'Niort', '79000', 'Deux-Sèvres', 'D1', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.122484+00', '2026-11-08 16:00:47.122484+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('26ca4463-9326-4167-b245-d0b13b991ae0', 'Bressuire Palet Club', NULL, 'BRE', NULL, NULL, 'Bressuire', '79000', 'Deux-Sèvres', 'D1', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.123857+00', '2026-11-08 16:00:47.123857+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('5dd5a382-2320-432f-b642-7843ba63bfd1', 'Parthenay Palet Club', NULL, 'PAR', NULL, NULL, 'Parthenay', '79000', 'Deux-Sèvres', 'D1', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.125156+00', '2026-11-08 16:00:47.125157+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('4fb9bb03-002b-4b56-ab55-e0f1776186d2', 'Thouars Palet Club', NULL, 'THO', NULL, NULL, 'Thouars', '79000', 'Deux-Sèvres', 'D1', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.126069+00', '2026-11-08 16:00:47.126069+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('fa5ddaff-3f77-4b34-b485-9e21cb22c13c', 'Saint-Maixent-l''École Palet Club', NULL, 'SAI', NULL, NULL, 'Saint-Maixent-l''École', '79000', 'Deux-Sèvres', 'D1', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.126978+00', '2026-11-08 16:00:47.126979+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('545ff5f3-7dd6-40ad-9416-1115b4cfa9d4', 'Châtillon-sur-Sèvre Palet Club', NULL, 'CHÂ', NULL, NULL, 'Châtillon-sur-Sèvre', '79000', 'Deux-Sèvres', 'D1', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.127751+00', '2026-11-08 16:00:47.127751+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('8b9a4990-0814-44fb-8c56-10f0201f0de6', 'Cerizay Palet Club', NULL, 'CER', NULL, NULL, 'Cerizay', '79000', 'Deux-Sèvres', 'D2', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.128514+00', '2026-11-08 16:00:47.128514+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('47fbab79-1e19-485e-bef5-872fc833a7e3', 'Argenton-les-Vallées Palet Club', NULL, 'ARG', NULL, NULL, 'Argenton-les-Vallées', '79000', 'Deux-Sèvres', 'D2', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.129291+00', '2026-11-08 16:00:47.129291+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('905d0494-d668-4c7f-a7bf-1065660da743', 'Mauléon Palet Club', NULL, 'MAU', NULL, NULL, 'Mauléon', '79000', 'Deux-Sèvres', 'D2', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.130328+00', '2026-11-08 16:00:47.130328+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('e7dc17c0-a2db-49f1-a0d6-9ef9cda493bb', 'Airvault Palet Club', NULL, 'AIR', NULL, NULL, 'Airvault', '79000', 'Deux-Sèvres', 'D2', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.131424+00', '2026-11-08 16:00:47.131424+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('31c4957a-3cc3-4e60-9d37-5a8235e86772', 'Saint-Porchaire Palet Club', NULL, 'SAI', NULL, NULL, 'Saint-Porchaire', '79000', 'Deux-Sèvres', 'D2', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.132405+00', '2026-11-08 16:00:47.132405+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('35f6a35f-3630-4fac-a771-10066938373c', 'Frontenay-Rohan-Rohan Palet Club', NULL, 'FRO', NULL, NULL, 'Frontenay-Rohan-Rohan', '79000', 'Deux-Sèvres', 'D2', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.133414+00', '2026-11-08 16:00:47.133414+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('b976e92a-9473-4f7e-b102-f81a2d869714', 'Coulonges-sur-l''Autize Palet Club', NULL, 'COU', NULL, NULL, 'Coulonges-sur-l''Autize', '79000', 'Deux-Sèvres', 'D3', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.134375+00', '2026-11-08 16:00:47.134375+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('caee29a6-c1af-4d74-8197-402f7654633d', 'Melle Palet Club', NULL, 'MEL', NULL, NULL, 'Melle', '79000', 'Deux-Sèvres', 'D3', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.135333+00', '2026-11-08 16:00:47.135333+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('05867f0a-8049-42f8-8c4f-f4d43f7c7094', 'Beauvoir-sur-Niort Palet Club', NULL, 'BEA', NULL, NULL, 'Beauvoir-sur-Niort', '79000', 'Deux-Sèvres', 'D3', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.136144+00', '2026-11-08 16:00:47.136145+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('926259b6-de06-4fd6-ab9b-5146b49d2edd', 'Échiré Palet Club', NULL, 'ECH', NULL, NULL, 'Échiré', '79000', 'Deux-Sèvres', 'D3', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.137161+00', '2026-11-08 16:00:47.137161+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('bcbcdcaa-08f1-4158-b94e-a2411141ab13', 'Sainte-Ouenne Palet Club', NULL, 'SAI', NULL, NULL, 'Sainte-Ouenne', '79000', 'Deux-Sèvres', 'D3', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.138292+00', '2026-11-08 16:00:47.138292+00');
INSERT INTO public.clubs (id, name, nickname, code, logo, address, city, postal_code, league, division, status, players_count, teams_count, contact_email, contact_phone, website, social, created_at, updated_at) VALUES ('6b13369e-9fdb-43d5-8808-f811bfb51055', 'Vasles Palet Club', NULL, 'VAS', NULL, NULL, 'Vasles', '79000', 'Deux-Sèvres', 'D3', 'active', 0, 0, NULL, NULL, NULL, '{"twitter": null, "facebook": null, "instagram": null}', '2026-11-08 16:00:47.139325+00', '2026-11-08 16:00:47.139325+00');


--
-- Data for Name: divisions; Type: TABLE DATA; Schema: public; Owner: -
--

INSERT INTO public.divisions (id, name, league, season, "position", created_at, updated_at) VALUES ('185420b2-3a6a-4d2a-acea-53f98733eee6', 'D1', 'Deux-Sèvres', '2026-2027', 1, '2026-11-08 14:14:57.919667+00', '2026-11-08 14:14:57.919667+00');
INSERT INTO public.divisions (id, name, league, season, "position", created_at, updated_at) VALUES ('ff889101-9233-4f52-a032-ba486da2d62e', 'D2', 'Deux-Sèvres', '2026-2027', 2, '2026-11-08 14:14:57.943486+00', '2026-11-08 14:14:57.943486+00');
INSERT INTO public.divisions (id, name, league, season, "position", created_at, updated_at) VALUES ('b7e640ec-b703-4c6d-b8e7-0605c118b315', 'D3', 'Deux-Sèvres', '2026-2027', 3, '2026-11-08 14:14:57.95278+00', '2026-11-08 14:14:57.95278+00');


--
-- Data for Name: matches : DÉPLACÉ (issue #55)
-- Les matchs et classements sont insérés par le backend (seed_dev_data)
-- APRÈS les équipes (dev-data/matches.sql, championship_classifications.sql),
-- pour garantir la cohérence des clés étrangères (migration 0015).
-- Sur une base existante, la migration 0015 nettoie les orphelins.

--



--
-- PostgreSQL database dump complete
--

\unrestrict EmOoCkdvppAODdcgCo9pzbbnN9GIceM9Pgt4oiFqd6lA3USjdxBPrdjTdVVAgrH

