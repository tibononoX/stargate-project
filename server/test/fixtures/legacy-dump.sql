-- MySQL dump 10.13  Distrib 8.0.31, for Linux (x86_64)
-- Made-up data in the shape of the production dump (all databases, mysqldump defaults).
-- The password of every account is "legacy-test-password".

/*!40101 SET @OLD_CHARACTER_SET_CLIENT=@@CHARACTER_SET_CLIENT */;
/*!40103 SET @OLD_TIME_ZONE=@@TIME_ZONE */;
/*!40103 SET TIME_ZONE='+00:00' */;

CREATE DATABASE /*!32312 IF NOT EXISTS*/ `mysql` /*!40100 DEFAULT CHARACTER SET utf8mb4 */;

USE `mysql`;

DROP TABLE IF EXISTS `user`;
CREATE TABLE `user` (
  `Host` char(255) NOT NULL DEFAULT '',
  `User` char(32) NOT NULL DEFAULT '',
  PRIMARY KEY (`Host`,`User`)
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb3;

LOCK TABLES `user` WRITE;
INSERT INTO `user` VALUES ('localhost','root'),('%','root');
UNLOCK TABLES;

CREATE DATABASE /*!32312 IF NOT EXISTS*/ `stargate_db` /*!40100 DEFAULT CHARACTER SET utf8mb4 */;

USE `stargate_db`;

DROP TABLE IF EXISTS `glyph`;
CREATE TABLE `glyph` (
  `id` int NOT NULL AUTO_INCREMENT,
  `letter` varchar(1) DEFAULT NULL,
  `label` varchar(255) DEFAULT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB AUTO_INCREMENT=41 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

LOCK TABLES `glyph` WRITE;
INSERT INTO `glyph` VALUES (1,'A','Earth'),(2,'B','Crater (renamed)'),(40,'n','Abydos');
UNLOCK TABLES;

DROP TABLE IF EXISTS `planet`;
CREATE TABLE `planet` (
  `id` int NOT NULL AUTO_INCREMENT,
  `seed` int NOT NULL,
  `frontColor` varchar(255) NOT NULL,
  `midColor` varchar(255) NOT NULL,
  `skyColor` varchar(255) NOT NULL,
  `planetName` varchar(255) NOT NULL,
  `gateAddress` varchar(8) NOT NULL,
  `poo` int NOT NULL,
  `dialMode` enum('EARTH','DHD') NOT NULL,
  `userId` int DEFAULT NULL,
  PRIMARY KEY (`id`)
) ENGINE=InnoDB AUTO_INCREMENT=9 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

LOCK TABLES `planet` WRITE;
INSERT INTO `planet` VALUES (1,0,'linear-gradient(180deg, #1a3a1a 0%, #0d200d 100%)','rgba(20, 60, 20, 1)','linear-gradient(0deg, #87ceeb 0%, #1e90ff 100%)','Earth','bZEjKc',1,'EARTH',NULL),(2,12487,'linear-gradient(0deg, #c2a35a 0%, #a07c3a 100%)','rgba(190, 160, 90, 1)','radial-gradient(circle, #ffd27a 0%, #e8a33c 100%)','Abydos','aGOfLd',40,'DHD',NULL),(3,5268,'rgba(1,2,3,1)','rgba(4,5,6,1)','rgba(7,8,9,1)','Tollan','FgakKR',2,'DHD',NULL),(4,-9,'rgba(1,1,1,1)','rgba(2,2,2,1)','rgba(3,3,3,1)','  Chulak ','MNOPQR',19,'DHD',1),(5,42,'rgba(1,1,1,1)','rgba(2,2,2,1)','rgba(3,3,3,1)','Dup Address','MNOPQR',20,'DHD',2);
INSERT INTO `planet` VALUES (6,7,'rgba(1,1,1,1)','rgba(2,2,2,1)','rgba(3,3,3,1)','Short Address','MNOPQ',20,'DHD',NULL),(7,1110110000,'rgba(1,1,1,1)','rgba(2,2,2,1)','rgba(3,3,3,1)','Orphan','CDEFGH',20,'EARTH',99),(8,8,'rgba(1,1,1,1)','rgba(2,2,2,1)','rgba(3,3,3,1)','chulak','STUVWX',2,'DHD',NULL);
UNLOCK TABLES;

DROP TABLE IF EXISTS `user`;
CREATE TABLE `user` (
  `id` int NOT NULL AUTO_INCREMENT,
  `username` varchar(255) NOT NULL,
  `email` varchar(255) NOT NULL,
  `password` varchar(255) NOT NULL,
  `creationDate` timestamp NULL DEFAULT CURRENT_TIMESTAMP,
  `current_location_id` int NOT NULL DEFAULT '1',
  `role` enum('Admin','User') NOT NULL DEFAULT 'User',
  PRIMARY KEY (`id`)
) ENGINE=InnoDB AUTO_INCREMENT=6 DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_0900_ai_ci;

LOCK TABLES `user` WRITE;
INSERT INTO `user` VALUES (1,'Hammond','hammond@example.test','$argon2id$v=19$m=4096,t=3,p=1$qPgz8WW/uJmACNf5R/n+HQ$Rub97ZSLD5ebkupjRs/0yoUbtaStHAQqFAT6auuDqqA','2022-11-09 10:12:33',4,'Admin'),(2,'O\'Neill','jack@example.test','$argon2id$v=19$m=4096,t=3,p=1$qPgz8WW/uJmACNf5R/n+HQ$Rub97ZSLD5ebkupjRs/0yoUbtaStHAQqFAT6auuDqqA','2023-01-02 03:04:05',1,'User'),(3,'Carter','JACK@example.test','$argon2id$v=19$m=4096,t=3,p=1$qPgz8WW/uJmACNf5R/n+HQ$Rub97ZSLD5ebkupjRs/0yoUbtaStHAQqFAT6auuDqqA','2023-01-02 03:04:06',1,'User'),(4,'Teal\\c','not-an-email','$argon2id$v=19$m=4096,t=3,p=1$qPgz8WW/uJmACNf5R/n+HQ$Rub97ZSLD5ebkupjRs/0yoUbtaStHAQqFAT6auuDqqA','2024-06-07 08:09:10',6,'User');
INSERT INTO `user` VALUES (5,'Daniel\nJackson','daniel@example.test','$argon2id$v=19$m=4096,t=3,p=1$qPgz8WW/uJmACNf5R/n+HQ$Rub97ZSLD5ebkupjRs/0yoUbtaStHAQqFAT6auuDqqA',NULL,2,'User');
UNLOCK TABLES;

/*!40103 SET TIME_ZONE=@OLD_TIME_ZONE */;
-- Dump completed on 2026-11-28  3:00:01
