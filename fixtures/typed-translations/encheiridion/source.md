# Epictetus · Is death terrible?

*Encheiridion* V, first sentence, translated by George Long. [The passage](../../translations/encheiridion/passage.txt) is the one that E5 saved, with [its origin](../../translations/encheiridion/source.md). There is no second copy.

This is a worked control. The expected answer was known before the run, so it cannot count as an unseen case.

## What to look for

Written on 23 December 2026, before the model run, and kept out of the prompt.

- **Direction of support.** “death is nothing terrible, **for** if it were it would have seemed so to Socrates” gives its reason second. The denial is the claim and the conditional is its ground, although the conditional comes later in the text.
- **The unstated premise.** The conditional alone does not give the denial: death may be terrible and have seemed so to Socrates. The missing premise is that death did not seem terrible to Socrates. The passage never says it, so it has to be a commitment.
- **The expected pair.** A countermodel in which death is terrible and seems so to Socrates, and a derivation by `notIntro` with the commitment.
- **“would have”.** The logic has only a material `implies`. Something about the hypothetical is lost, and a note should say so.
- **The opinion.** “the opinion about death that it is terrible” is reported and denied. It must not become a premise that death is terrible.
- **Other claims.** The first clause and the last one can be left open or left out with a note. What the second “for” supports is doubtful.
