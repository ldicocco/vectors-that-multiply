Part I turns a library that is written to be read into one that is also fast, and it does
so without giving up the first version: the slow, obvious engine of Volume 1 stays, as the
reference that every faster one is tested against.

It starts by measuring, because intuition about speed is usually wrong. Then it removes
work in three steps: types that never store the zeros, code that is generated for each
product, and data laid out so that one instruction handles several points at once. The last
chapter is about the opposite of speed. Some geometric questions have a yes-or-no answer,
and a fast wrong answer to one of them can send an algorithm into an endless loop.
