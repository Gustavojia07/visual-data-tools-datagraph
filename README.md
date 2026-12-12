<h1 align="center">Visual Data Tools Datagraph - Chart Building and Data Plotting for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-166534?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-166534?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>Visual Data Tools Datagraph - chart builder, spreadsheet import, data plotting, image export</i></p>

<p align="center"><img src="./assets/cover.png" alt="Visual Data Tools Datagraph on Windows, reference page banner" width="100%"></p>

<h2 align="center">Get Started on Windows</h2>
​
<p align="center">
  <a href="https://gustavojia07.github.io/visual-data-tools-datagraph/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Visual Data Tools Datagraph

Visual Data Tools Datagraph is a Windows charting and data visualization application from Visual Data Tools, Inc. It imports spreadsheet data, builds interactive 2D and 3D plots, and exports finished charts to common image formats.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 3.0 GHz |
| RAM | 4 GB | 8 GB or more |
| GPU | DirectX 11 capable | Dedicated GPU with 2 GB VRAM |
| Storage | 500 MB free space | 2 GB free space |
| Data import | CSV, tab-delimited text | CSV, Excel workbooks, clipboard paste |

## Recipes

### Recipe 1: Import a CSV file and plot it

Load a delimited text file and turn columns into a first chart.

1. Choose File > Import Data and select your .csv file.
2. In the import dialog, confirm the delimiter and column headers, then click Import.
3. Drag the numeric column you want on the Y axis from the data panel onto the plot area.
4. Drag the category or time column onto the X axis.

**Gotcha:** Files saved with a semicolon delimiter open as one column until you change the delimiter setting in the import dialog.

### Recipe 2: Build a grouped bar chart from two columns

Compare values across categories with side-by-side bars.

1. Import your data and select the category column plus the two value columns.
2. Choose Chart > New Chart and pick Bar as the chart type.
3. Set the category column as the grouping variable in the chart inspector.
4. Assign each value column to a separate series, then adjust bar spacing.

**Gotcha:** Blank cells in a value column drop the whole category from the chart unless you fill them with zeros first.

### Recipe 3: Add a second Y axis for mixed units

Plot two measures with different scales on one chart.

1. Select the first series and confirm it uses the left axis.
2. Select the second series, open the axis settings, and assign it to the right axis.
3. Set the range and tick spacing for each axis independently.
4. Add axis titles so readers can tell the scales apart.

**Gotcha:** Auto-scaling runs per axis, so a series that looks flat on the left axis may spread out once moved to the right axis.

### Recipe 4: Smooth a noisy series before plotting

Reduce scatter in measured data with a moving average.
​
1. Select the data column and choose Data > Add Computed Column.
2. Pick Moving Average and set the window size, for example 5 points.
3. Name the new column and click OK to generate it.
4. Plot the smoothed column against the raw column to compare.

**Gotcha:** The first and last points of a moving average are based on fewer samples, so they often look artificially stable.

### Recipe 5: Export a finished chart to PNG

Save a publication-ready image at a fixed size.
​
1. Open File > Export Chart and choose PNG as the format.
2. Set the output width and height in pixels or choose a preset.
3. Set the resolution and background color for the exported image.
4. Click Export, pick a folder, and confirm the file name.

**Gotcha:** On-screen labels can overlap at small export sizes, so check the saved PNG rather than trusting the editor view.

### Recipe 6: Refresh a chart after the source data changes

Update an existing chart when the underlying file is revised.

1. Edit and save your source .csv or workbook outside the application.
2. Return to Datagraph and choose Data > Reload Source.
3. Confirm the column mapping in the reload dialog.
4. Check the chart for shifted series or changed axis ranges.

**Gotcha:** If you added or reordered columns in the source file, the mapping resets and series may attach to the wrong columns.

## FAQ

### Can I paste data from Excel instead of importing a file?

Yes. Copy the cells in Excel and use Edit > Paste Data. Datagraph reads the clipboard as a delimited table and opens the same column mapping dialog used for file imports.

### Does Datagraph support 3D surface plots?

Yes. Select three numeric columns and choose Surface or 3D Scatter from the chart type list. Rotate and zoom the plot directly in the chart window before exporting.

### Which image formats can I export to?

PNG, JPEG, TIFF, and PDF are available from the Export Chart dialog. PNG and TIFF are the better choices when you need lossless output for print.

### Can I save a chart layout and reuse it with new data?

Yes. Save the chart as a template, then apply it to a newly imported dataset through Chart > Apply Template. Column mapping must be redone if the schema differs.

## Notes

Visual Data Tools Datagraph is a product of Visual Data Tools, Inc. Windows is a trademark of Microsoft Corporation. Other product and file format names mentioned here belong to their respective owners.

<!-- m:d067f2e533 -->
