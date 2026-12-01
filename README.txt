From: Ada Lovelace, Product Manager
To: Rust team
Subject: Taking over the inventory software (TASK: INV-001)

Hi team!

Good news! We've now taken over the inventory software project for our new
client. The previous vendor went bankrupt, the hosted application is on fire,
and users can't find the devices they need. It's all a bit of a mess.

The old system was written in (you guessed it) Perl, and the tape drives with
the source code have long been lost. The client wants a replacement in Rust. I've
heard that you've all recently completed that amazing Rust workshop, so this is a
great opportunity to put your skills to good use!

Our first job is to recover a trustworthy inventory from the last exports. A
competing vendor is doing the same, and our client will compare the results, so
we need to do a great job. You surely won't let me down.

The files use a proprietary format called Common Record Archive Blocks (".crab").
Unfortunately, we don't have a working parser. Fortunately, IT managed to find
an old manual (docs/CRAB-FORMAT.txt). Some files contain different parts of the
inventory; others are copies or revised versions. We don't know which are up to
date, and some records are damaged. I'm so sorry.

Matthias was kind enough to put the agreed recovery rules and output format in INV-001
(docs/TASK.md). (First task in our new JIRA board, yay!) Please give it a good
read.

I expect you to work together as a team. You may divide the work as you see fit.
Please send me the final code and the recovered inventory as TSV. Maybe add some
docs to explain what you did and if you ran into any problems. If you have
questions, please ask me, Matthias, or Alex.

Thanks and good luck!
Ada
