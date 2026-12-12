# Playing with color

## Color space vs color representation

While people use the terms "color space" and "color model" interchangeably, here
we mention "color space" when it's about the combination of color gamut, primary
color representation and transfer function (such as sRGB or linear sRGB), and we
mention "color representation" when it's about how the color is represented as
vector of numbers (such as RGB, HSL or Lch).

### Color space

Here we define a color space as a combination of 3 different items:

- **Color gamut**: The area as marked on chromaticity diagram where the color
  inside that area can be represented within color space's limit.

- **Primary representation**: The main color representation where the default
  color mixing operation happens through linear interpolation.

- **Transfer function**: A function that transform non-linear to linear color
  channel values. The main purpose is to prepare the linear color channel values
  for matrix multiplication step when converting from source color space to PCS.

  $$\text{Linear} = f(\text{Non-linear})$$

  $$\text{Non-linear} = f^{-1}(\text{Linear})$$

### Primary vs alternative color representations

The primary color representation is the color representation where all color
channel values are mixed by linearly interpolating with target values. For
example, sRGB's primary color representation is RGB, while Oklab's primary color
representation is Lab.

The alternative color representations are not meant to be used for mixing color
(except in some cases where user do want to mix with those representations, like
rainbow gradients for example, but we are assuming user want "the default
behavior" here). These representations are meant to be used for presenting color
values to user in a way that user would understand (e.g. instead of Lab values,
user now see "100% luminance, 0.50 chroma, 45deg hue").

## Profile connecting space

Every conversion between space in one color profile to another have to go
through so-called "profile connecting space" (PCS for short). In our apps where
color play an important part (e.g. graphics design or drawing), the colors are
first converted from source color space to XYZ D50, then from XYZ D50 to target
color space.

$$\text{Document Color} \rightarrow \text{XYZ}_\text{D50} \rightarrow \text{Display Color}$$

We picked XYZ D50 simply because ICC v4 profile also uses XYZ D50 as profile
connecting space.

## Rendering intents

All 4 rendering intents that we describe here are basically from
[ICC.1:2022][icc1-2022].

### Relative colorimetric

Relative colorimetric (also known as media-relative colorimetric intent) is a
rendering intent that maps the tristimulus values such that the white point of
source color space is mapped to D50 of profile connecting space (since we are
using D50 for PCS).

### Absolute colorimetric

Absolute colorimetric keeps the tristimulus values of source white point as-is
(so no chromatic adaptation step at the end of source to PCS conversion here).
But since our own color profile format only defines transformation from source
to XYZ D50 with chromatic adaptation already included, we have to reverse the
chromatic adaptation step.

### Percentual and saturation intent

For perceptual intent, we are not going to provide any color profiles that
support this out of the box due to how perceptual intent work. To actually use
this rendering intent, user would need to have a pair of compatible profiles:
one for source (e.g. photo or document) and another one for output (e.g.
printer). The output profile's perceptual intent data must be designed to
compress just the gamut of source space into the output space.

We also don't provide saturation intent out of the box, but, again, user can
still provide profiles that defined the path for saturation rendering intent.
This one is more for simple graphics like charts or simple shapes, and is not
intended to be used for photo or graphics design.

## Beyond ICC profile

We initially wanted to store the description of various color spaces in ICC v4
profile format. Unfortunately, ICC v4 have some limitations that can't be used
to store some color spaces, like cone responses in Oklab are unbounded (where
ICC TRC curves are clamped to $[0; 1]$) or doing realistic color mixing for
example. We decided to make an alternative profile format just for storing these
special color profiles.

### General concept

A color profile defines the transformation from color channel values of source
color space to XYZ values of profile connecting space, along with white point
and (optional) chromatic adaptation data for absolute colorimetric rendering
intent. If white point is omitted, the color space is considered to have been
defined under D50 illuminant. If chromatic adaptation data is omitted, the color
profile is considered to be using Bradford transform to chromatically adapts to
D50 illuminant.

The transformation part is essentially a list of transformation blocks, where
each block convert from an n-th dimension vector of numbers to another
m-dimension vector of numbers (where n and m can be equals or different). For
example, a color profile can be described as follows:

$$\text{RGB} \rightarrow f \rightarrow \textbf{M} \rightarrow \text{PCS}$$

In this color profile, there are 2 transformation blocks:

- The $f$ block is a transfer function that convert non-linear values from
  $\text{RGB}$ stage to linear values: $f(\text{RGB})$

- The $\textbf{M}$ block is a matrix multiplication to apply on result of
  previous block: $\textbf{M} \times f(\text{RGB})$

The color profile's final transformation is
$\text{PCS} = \textbf{M} \times f(\text{RGB})$

Color profile also provides the tristimulus values of white point for absolute
colorimetric rendering intent.

Unlike ICC v4, there are no link profiles (direct conversion from one color
space to another without PCS) and each profile only describe 1 transformation
path (perceptual/saturation intents must be described on separate profiles).

### Transformation blocks

We define the following transformation blocks a color profile can have:

- The transfer function block, which apply transfer functions on each incoming
  values;
- The $n \times m$ matrix block (n rows, m columns), which transforms from m-th
  dimension vector to n-th dimension vector;
- The select block, which select some values from previous vector to new vector;
- The bias block, which adds some amount to all values in vector (subtracts if
  the bias is negative);
- The lookup table block, which is designed for some color spaces that can't
  simply be transformed using basic linear algebra.

One very important thing is that all transformation blocks must be reversible,
which means:

- Matrices must be invertable;
- Transfer functions must be invertable;
- Lookup table must be defined in two ways: one map forward to PCS, and another
  map backward to source.

### Example: Describing Oklab

The Oklab color space is described in [this page][oklab], but basically, it
consists of following:

1. Matrix block ${\textbf{M}_2}^{-1}$
1. Transfer function $f(x) = x^3$
1. Matrix block ${\textbf{M}_1}^{-1}$
1. Matrix block $\textbf{M}_\text{chad}$ (chromatic adaptation, since the
   original document only describes the transformation between Oklab and XYZ
   D65)

The above steps can be described as a simple math equation:

$$\text{PCS} = \textbf{M}_\text{chad} \times {\textbf{M}_1}^{-1} \times f({\textbf{M}_2}^{-1} \times \text{Lab})$$

If user is using absolute colorimetric, there is another step that need to be
added, which is reversing $\textbf{M}_\text{chad}$:

$$\text{PCS} = {\textbf{M}_\text{chad}}^{-1} \times \textbf{M}_\text{chad} \times {\textbf{M}_1}^{-1} \times f({\textbf{M}_2}^{-1} \times \text{Lab})$$

[oklab]: https://bottosson.github.io/posts/oklab
[icc1-2022]: https://media.color.org/icc1-2022.pdf
