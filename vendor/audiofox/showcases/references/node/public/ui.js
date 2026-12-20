// SPDX-License-Identifier: GPL-2.0-or-later OR Apache-2.0
// Audiofox, the audio capturer!
// Copyright (c) 2026 foxberries

/**
 * IPC reference to the AudioManager on the main thread.
 * @type {import("audiofox").AudioManager | undefined}
 **/
let manager;

/**
 * Capturable sources of audio selected by the user.
 * @type {import("audiofox").AudioSources}
 **/
let sources = [];

/**
 * The dropdown toggle of the audio source selector.
 * @type {HTMLElement}
 **/
const dropdown = document.getElementById("dropdown");

/**
 * The source list of the audio source selector.
 * @type {HTMLElement}
 **/
const sourceList = document.getElementById("sources");

// Initialize the UI on load
document.addEventListener("DOMContentLoaded", async () => {
    /**
     * The Audiofox interface exposed by the contextBridge. Note that we must
     * await non-void method calls due to its internal use of invoke().
     * @type {import("audiofox") | undefined}
     **/
    let audiofox = window.audiofox;

    // Do not continue if Audiofox cannot be found
    if (audiofox === undefined) {
        console.error("Audiofox could not be loaded from the contextBridge.");
    }
    // Otherwise, initialize a new AudioManager
    else {
        manager = await audiofox.start();
    }

    // Open the dropdown menu on click
    dropdown.addEventListener("click", async () => {
        dropdown.classList.toggle("expanded");
        if (!sourceList.classList.toggle("sources-hidden")) {
            await listSources();
        }
    });

    // Close the dropdown menu when clicking elsewhere
    document.addEventListener("click", (event) => {
        if (!(dropdown.contains(event.target) || sourceList.contains(event.target))) {
            dropdown.classList.remove("expanded");
            sourceList.classList.add("sources-hidden");
        }
    });
});

/** Refresh the AudioSources displayed by the source selector. */
async function listSources() {
    sourceList.innerHTML = "";

    // If the manager is inaccessible, we are in an invalid state
    if (manager === undefined) {
        renderPlaceholder("Run this example with Electron!");
        return;
    }

    // Get new sources from the AudioManager
    try {
        const newSources = (await manager.list())
            .sort().filter((source) => source.name !== "Electron");

        // If we have no sources, end early
        if (newSources.length === 0) {
            renderPlaceholder("Play some audio to capture!");
            return;
        }

        // Populate dropdown with new sources
        newSources.forEach((source) => {
            // Create a new row in the dropdown
            const div = document.createElement("div");
            div.className = "source-item";

            // Create a new checkbox
            const checkbox = document.createElement("input");
            checkbox.type = "checkbox";
            checkbox.value = source.name;

            // Set the default value
            const isSelected = sources.some((s) => s.name === source.name);
            checkbox.checked = isSelected;

            // Create the source label
            const label = document.createElement("label");
            label.textContent = source.name;

            // Set the click handler for the checkbox
            checkbox.addEventListener("change", () => {
                if (checkbox.checked) {
                    sources.push(source);
                } else {
                    sources = sources.filter((s) => s.name !== source.name);
                }
            });

            // Extend this behavior to the whole row
            div.addEventListener("click", (e) => {
                if (e.target !== checkbox) {
                    checkbox.checked = !checkbox.checked;
                    checkbox.dispatchEvent(new Event("change"));
                }
            });

            // Render the elements
            div.appendChild(checkbox);
            div.appendChild(label);
            sourceList.appendChild(div);
        });
    } catch (e) {
        console.error("Failed to list audio sources: ", e);
    }

    /**
     * Render placeholder text in source selector dropdown.
     * @param {string} text
     */
    function renderPlaceholder(text) {
        const placeholder = document.createElement("div");
        placeholder.className = "source-placeholder";
        placeholder.textContent = text;
        sourceList.appendChild(placeholder);
    }
}
